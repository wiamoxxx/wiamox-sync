//! Backup profiles: what is saved on disk and how it becomes an rsync command line.

use crate::catalog::{Kind, CATALOG};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Ssh {
    pub port: Option<u16>,
    pub identity_file: String,
    /// Extra ssh arguments, e.g. `-o StrictHostKeyChecking=accept-new`.
    pub extra: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Schedule {
    /// none | hourly | daily | weekly | custom
    pub kind: String,
    /// HH:MM for daily and weekly.
    pub time: String,
    /// Mon..Sun for weekly.
    pub weekday: String,
    /// systemd OnCalendar expression for custom.
    pub calendar: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Profile {
    pub name: String,
    pub sources: Vec<String>,
    pub dest: String,
    pub ssh: Ssh,
    pub schedule: Schedule,
    /// catalog id -> true | "text" | ["a","b"]
    pub options: BTreeMap<String, Value>,
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")).join("wiamox-sync")
}

fn profiles_dir() -> PathBuf {
    config_dir().join("profiles")
}

pub fn slug(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect();
    s.trim_matches('-').to_lowercase()
}

pub fn list() -> Vec<Profile> {
    let mut v: Vec<Profile> = fs::read_dir(profiles_dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| fs::read_to_string(e.path()).ok())
        .filter_map(|s| serde_json::from_str(&s).ok())
        .collect();
    v.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    v
}

pub fn load(name: &str) -> Result<Profile, String> {
    let p = profiles_dir().join(format!("{}.json", slug(name)));
    let s = fs::read_to_string(&p).map_err(|e| format!("profile “{name}”: {e}"))?;
    serde_json::from_str(&s).map_err(|e| e.to_string())
}

pub fn save(p: &Profile) -> Result<(), String> {
    if slug(&p.name).is_empty() {
        return Err("Give the profile a name first.".into());
    }
    fs::create_dir_all(profiles_dir()).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(p).map_err(|e| e.to_string())?;
    fs::write(profiles_dir().join(format!("{}.json", slug(&p.name))), json).map_err(|e| e.to_string())
}

pub fn delete(name: &str) -> Result<(), String> {
    fs::remove_file(profiles_dir().join(format!("{}.json", slug(name)))).map_err(|e| e.to_string())
}

fn truthy(v: &Value) -> bool {
    matches!(v, Value::Bool(true))
}

fn quote_ssh(s: &str) -> String {
    if s.chars().any(|c| c.is_whitespace() || c == '\'' || c == '"') {
        format!("'{}'", s.replace('\'', "'\\''"))
    } else {
        s.to_string()
    }
}

/// Build the argument list (without the rsync program itself).
/// `dry_run` adds `-n -i`; `machine` adds the flags the progress parser needs.
pub fn build_args(p: &Profile, dry_run: bool, machine: bool) -> Result<Vec<String>, String> {
    if p.sources.iter().all(|s| s.trim().is_empty()) {
        return Err("Add at least one source.".into());
    }
    if p.dest.trim().is_empty() {
        return Err("Choose a destination.".into());
    }
    let mut a: Vec<String> = Vec::new();
    let mut has_rsh = false;

    for opt in CATALOG {
        let Some(v) = p.options.get(opt.id) else { continue };
        match opt.kind {
            Kind::Flag => {
                if truthy(v) {
                    a.push(opt.flag.to_string());
                }
            }
            Kind::Text | Kind::Number | Kind::Path => {
                if let Some(s) = v.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                    if opt.id == "rsh" {
                        has_rsh = true;
                    }
                    a.push(format!("{}={}", opt.flag, s));
                }
            }
            Kind::List => {
                for s in v.as_array().into_iter().flatten().filter_map(Value::as_str) {
                    if !s.trim().is_empty() {
                        a.push(format!("{}={}", opt.flag, s));
                    }
                }
            }
            Kind::Radio(choices) => {
                if let Some(s) = v.as_str() {
                    if choices.iter().any(|(f, _)| *f == s) {
                        a.push(s.to_string());
                    }
                }
            }
        }
    }

    // Built-in SSH setup, unless the user wrote their own remote shell command.
    let remote = p.sources.iter().chain(std::iter::once(&p.dest)).any(|s| is_remote(s));
    if remote && !has_rsh {
        let mut ssh = vec!["ssh".to_string()];
        if let Some(port) = p.ssh.port {
            ssh.push("-p".into());
            ssh.push(port.to_string());
        }
        if !p.ssh.identity_file.trim().is_empty() {
            ssh.push("-i".into());
            ssh.push(quote_ssh(p.ssh.identity_file.trim()));
        }
        // Never hang on a password prompt hidden from the GUI.
        ssh.push("-o".into());
        ssh.push("BatchMode=yes".into());
        if !p.ssh.extra.trim().is_empty() {
            ssh.push(p.ssh.extra.trim().to_string());
        }
        a.push("-e".into());
        a.push(ssh.join(" "));
    }

    if dry_run {
        a.push("--dry-run".into());
        if !a.iter().any(|x| x == "--itemize-changes") {
            a.push("--itemize-changes".into());
        }
    }
    if machine {
        a.extend(["--info=progress2", "--no-human-readable", "--outbuf=L"].map(String::from));
    }
    a.push("--".into());
    for s in &p.sources {
        if !s.trim().is_empty() {
            a.push(s.trim().to_string());
        }
    }
    a.push(p.dest.trim().to_string());
    Ok(a)
}

/// `user@host:path` or `host:path` or `rsync://…`, but not a Windows drive like `C:\`.
pub fn is_remote(s: &str) -> bool {
    let s = s.trim();
    if s.starts_with("rsync://") {
        return true;
    }
    match s.find(':') {
        Some(i) if i > 1 => !s[..i].contains('/'),
        _ => false,
    }
}
