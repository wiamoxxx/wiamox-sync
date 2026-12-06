//! Finds the bundled rsync, runs it and turns its output into events.

use crate::profile::{self, Profile};
use serde::Serialize;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

#[derive(Serialize, Clone)]
pub struct RsyncInfo {
    pub path: String,
    pub bundled: bool,
    pub version: String,
}

/// Bundled copy first (`wiamox-rsync` next to the app), then `$WIAMOX_RSYNC`,
/// then the system rsync (development only).
pub fn find_rsync() -> Option<(PathBuf, bool)> {
    let name = if cfg!(windows) { "wiamox-rsync.exe" } else { "wiamox-rsync" };
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for cand in [dir.join(name), dir.join("../lib/wiamox-sync").join(name)] {
                if cand.is_file() {
                    return Some((cand, true));
                }
            }
        }
    }
    if let Some(p) = std::env::var_os("WIAMOX_RSYNC").map(PathBuf::from).filter(|p| p.is_file()) {
        return Some((p, false));
    }
    std::env::var_os("PATH").and_then(|paths| {
        std::env::split_paths(&paths)
            .map(|d| d.join(if cfg!(windows) { "rsync.exe" } else { "rsync" }))
            .find(|p| p.is_file())
            .map(|p| (p, false))
    })
}

pub fn info() -> Result<RsyncInfo, String> {
    let (path, bundled) = find_rsync().ok_or("rsync was not found.")?;
    let out = Command::new(&path).arg("--version").output().map_err(|e| e.to_string())?;
    let version = String::from_utf8_lossy(&out.stdout).lines().next().unwrap_or("").to_string();
    Ok(RsyncInfo { path: path.display().to_string(), bundled, version })
}

#[derive(Serialize, Clone)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Event {
    Log { text: String, err: bool },
    Progress { bytes: u64, percent: u8, rate: String, eta: String, files_done: u64, files_total: u64 },
    Done { code: i32, dry_run: bool, cancelled: bool },
}

#[derive(Default)]
pub struct State {
    pub child: Mutex<Option<Child>>,
    pub cancelled: Mutex<bool>,
}

/// `  1234567  45%  12.3MB/s  0:00:12 (xfr#3, to-chk=10/50)`
fn parse_progress(line: &str) -> Option<Event> {
    let mut it = line.split_whitespace();
    let first = it.next()?;
    let digits: String = first.chars().filter(|c| c.is_ascii_digit()).collect();
    let bytes: u64 = digits.parse().ok()?;
    let percent: u8 = it.next()?.strip_suffix('%')?.parse().ok()?;
    let rate = it.next()?.to_string();
    let eta = it.next()?.to_string();
    let (mut done, mut total) = (0u64, 0u64);
    if let Some(chk) = line.split("to-chk=").nth(1).or_else(|| line.split("ir-chk=").nth(1)) {
        let chk = chk.trim_end_matches(')');
        if let Some((left, all)) = chk.split_once('/') {
            total = all.parse().unwrap_or(0);
            done = total.saturating_sub(left.parse().unwrap_or(0));
        }
    }
    Some(Event::Progress { bytes, percent, rate, eta, files_done: done, files_total: total })
}

fn pump<R: Read + Send + 'static>(mut r: R, err: bool, emit: Arc<dyn Fn(Event) + Send + Sync>) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let (mut buf, mut cur) = ([0u8; 8192], Vec::<u8>::new());
        let flush = |cur: &mut Vec<u8>| {
            if cur.is_empty() {
                return;
            }
            let line = String::from_utf8_lossy(cur).to_string();
            cur.clear();
            match if err { None } else { parse_progress(&line) } {
                Some(ev) => emit(ev),
                None => emit(Event::Log { text: line, err }),
            }
        };
        while let Ok(n) = r.read(&mut buf) {
            if n == 0 {
                break;
            }
            for &b in &buf[..n] {
                if b == b'\n' || b == b'\r' {
                    flush(&mut cur);
                } else {
                    cur.push(b);
                }
            }
        }
        flush(&mut cur);
    })
}

/// Blocking: returns when rsync has finished.
pub fn run(p: &Profile, dry_run: bool, state: Arc<State>, emit: Arc<dyn Fn(Event) + Send + Sync>) -> Result<i32, String> {
    let (rsync, _) = find_rsync().ok_or("rsync was not found.")?;
    let args = profile::build_args(p, dry_run, true)?;
    let mut cmd = Command::new(rsync);
    cmd.args(&args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("Could not start rsync: {e}"))?;
    let (out, err) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    *state.cancelled.lock().unwrap() = false;
    *state.child.lock().unwrap() = Some(child);
    let (t1, t2) = (pump(out, false, emit.clone()), pump(err, true, emit.clone()));
    let _ = (t1.join(), t2.join());
    let status = state.child.lock().unwrap().take().map(|mut c| c.wait());
    let code = status.and_then(Result::ok).and_then(|s| s.code()).unwrap_or(-1);
    let cancelled = *state.cancelled.lock().unwrap();
    emit(Event::Done { code, dry_run, cancelled });
    Ok(code)
}

pub fn cancel(state: &State) {
    *state.cancelled.lock().unwrap() = true;
    if let Some(c) = state.child.lock().unwrap().as_mut() {
        let _ = c.kill();
    }
}
