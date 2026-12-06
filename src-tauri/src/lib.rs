mod catalog;
mod profile;
mod runner;
mod schedule;

use profile::Profile;
use runner::{Event, State};
use std::sync::Arc;
use tauri::{Emitter, Manager};

#[tauri::command]
fn catalog() -> &'static [catalog::Opt] {
    catalog::CATALOG
}

#[tauri::command]
fn rsync_info() -> Result<runner::RsyncInfo, String> {
    runner::info()
}

#[tauri::command]
fn list_profiles() -> Vec<Profile> {
    profile::list()
}

#[tauri::command]
fn save_profile(profile: Profile) -> Result<(), String> {
    profile::save(&profile)
}

#[tauri::command]
fn delete_profile(name: String) -> Result<(), String> {
    let _ = schedule::apply(&Profile { name: name.clone(), ..Default::default() });
    profile::delete(&name)
}

#[tauri::command]
fn command_preview(profile: Profile, dry_run: bool) -> Result<String, String> {
    let args = profile::build_args(&profile, dry_run, false)?;
    let quote = |s: &String| {
        if s.chars().all(|c| c.is_ascii_alphanumeric() || "-_=./:@,%+".contains(c)) { s.clone() } else { format!("'{}'", s.replace('\'', "'\\''")) }
    };
    Ok(format!("rsync {}", args.iter().map(quote).collect::<Vec<_>>().join(" ")))
}

#[tauri::command]
fn set_schedule(profile: Profile) -> Result<String, String> {
    profile::save(&profile)?;
    schedule::apply(&profile)
}

#[tauri::command]
async fn start_run(app: tauri::AppHandle, state: tauri::State<'_, Arc<State>>, profile: Profile, dry_run: bool) -> Result<(), String> {
    if state.child.lock().unwrap().is_some() {
        return Err("A run is already in progress.".into());
    }
    let st = state.inner().clone();
    let emit: Arc<dyn Fn(Event) + Send + Sync> = Arc::new(move |ev| {
        let _ = app.emit("run-event", ev);
    });
    let emit2 = emit.clone();
    std::thread::spawn(move || {
        if let Err(e) = runner::run(&profile, dry_run, st, emit.clone()) {
            emit(Event::Log { text: e, err: true });
            emit(Event::Done { code: -1, dry_run, cancelled: false });
        }
    });
    let _ = emit2;
    Ok(())
}

#[tauri::command]
fn cancel_run(state: tauri::State<'_, Arc<State>>) {
    runner::cancel(&state);
}

/// `wiamox-sync --run <profile>`: no window, used by scheduled timers.
fn headless(name: &str) -> i32 {
    let p = match profile::load(name) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let emit: Arc<dyn Fn(Event) + Send + Sync> = Arc::new(|ev| {
        if let Event::Log { text, .. } = ev {
            println!("{text}");
        }
    });
    match runner::run(&p, false, Arc::new(State::default()), emit) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            2
        }
    }
}

pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--run") {
        match args.get(i + 1) {
            Some(n) => std::process::exit(headless(n)),
            None => {
                eprintln!("usage: wiamox-sync --run <profile>");
                std::process::exit(2);
            }
        }
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Arc::new(State::default()))
        .invoke_handler(tauri::generate_handler![
            catalog, rsync_info, list_profiles, save_profile, delete_profile,
            command_preview, set_schedule, start_run, cancel_run
        ])
        .setup(|app| {
            let _ = app.get_webview_window("main");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running WiamOX Sync");
}
