//! Scheduled runs. Linux: systemd user timers that call `wiamox-sync --run <profile>`.

use crate::profile::{slug, Profile};

#[cfg(target_os = "linux")]
mod imp {
    use super::*;
    use std::{fs, process::Command};

    fn unit_dir() -> std::path::PathBuf {
        dirs::config_dir().unwrap_or_default().join("systemd/user")
    }

    fn calendar(p: &Profile) -> Result<String, String> {
        let s = &p.schedule;
        let time = if s.time.is_empty() { "02:00" } else { &s.time };
        Ok(match s.kind.as_str() {
            "hourly" => "hourly".into(),
            "daily" => format!("*-*-* {time}:00"),
            "weekly" => format!("{} *-*-* {time}:00", if s.weekday.is_empty() { "Sun" } else { &s.weekday }),
            "custom" if !s.calendar.trim().is_empty() => s.calendar.trim().into(),
            _ => return Err("Choose when the backup should run.".into()),
        })
    }

    pub fn apply(p: &Profile) -> Result<String, String> {
        let id = format!("wiamox-sync-{}", slug(&p.name));
        let systemctl = |args: &[&str]| Command::new("systemctl").arg("--user").args(args).output();
        if p.schedule.kind == "none" || p.schedule.kind.is_empty() {
            let _ = systemctl(&["disable", "--now", &format!("{id}.timer")]);
            let _ = fs::remove_file(unit_dir().join(format!("{id}.timer")));
            let _ = fs::remove_file(unit_dir().join(format!("{id}.service")));
            let _ = systemctl(&["daemon-reload"]);
            return Ok("Schedule removed.".into());
        }
        let cal = calendar(p)?;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        fs::create_dir_all(unit_dir()).map_err(|e| e.to_string())?;
        let service = format!(
            "[Unit]\nDescription=WiamOX Sync: {name}\n\n[Service]\nType=oneshot\nExecStart=\"{exe}\" --run \"{name}\"\n",
            name = p.name,
            exe = exe.display()
        );
        let timer = format!(
            "[Unit]\nDescription=WiamOX Sync timer: {}\n\n[Timer]\nOnCalendar={cal}\nPersistent=true\n\n[Install]\nWantedBy=timers.target\n",
            p.name
        );
        fs::write(unit_dir().join(format!("{id}.service")), service).map_err(|e| e.to_string())?;
        fs::write(unit_dir().join(format!("{id}.timer")), timer).map_err(|e| e.to_string())?;
        systemctl(&["daemon-reload"]).map_err(|e| e.to_string())?;
        let out = systemctl(&["enable", "--now", &format!("{id}.timer")]).map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        Ok(format!("Scheduled: {cal}"))
    }
}

#[cfg(not(target_os = "linux"))]
mod imp {
    use super::*;
    pub fn apply(_: &Profile) -> Result<String, String> {
        Err("Scheduling on Windows arrives in version 2.".into())
    }
}

pub use imp::apply;
