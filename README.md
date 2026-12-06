<div align="center">

<img src="docs/logo.svg" alt="WiamOX logo" width="110">

# WiamOX Sync

**rsync, made beautiful.**
Back up your data with every rsync option one click away, in a single self-contained app.

[![License: GPL v3](https://img.shields.io/badge/license-GPLv3-38bdf8?style=flat-square)](#license)
[![Built with Tauri](https://img.shields.io/badge/built%20with-Rust%20%2B%20Tauri%202-60a5fa?style=flat-square)](https://tauri.app)
[![rsync](https://img.shields.io/badge/rsync-3.5.2%20(WiamOX%20edition)-a78bfa?style=flat-square)](rsync/README.md)
[![Platform](https://img.shields.io/badge/platform-Linux%20%C2%B7%20Windows%20soon-22d3ee?style=flat-square)](#roadmap)
[![Part of WiamOX](https://img.shields.io/badge/part%20of-WiamOX-0f1b2e?style=flat-square&labelColor=0f1b2e&color=22d3ee)](https://wiamox.com)

<br>

<img src="docs/screenshot-where.png" alt="WiamOX Sync main window" width="760">

</div>

---

## Why WiamOX Sync?

rsync is the best backup engine there is, and also one of the hardest to use: hundreds of options, a cryptic
manual and a trailing slash that decides whether your backup works. **WiamOX Sync keeps the engine and removes the pain.**

- 🎯 **Pick, don't type.** Choose what to back up and where. Everything else has sensible presets.
- 🔍 **See before you change.** *Preview changes* runs a dry run and lists every file that would be copied or deleted.
- 🎛️ **All of rsync, clickable.** About 150 options as switches, fields and pickers, grouped, searchable and explained in plain words. Dangerous ones are marked red.
- 📦 **One package, nothing else to install.** A rebranded, static `wiamox-rsync` lives inside the app. No Python, no runtime, no extra packages.
- ⏱️ **Live progress.** Percent, speed, ETA and a colour-coded file log, with a Stop button.
- 💾 **Saved backups and schedules.** Name a backup once; run it hourly, daily, weekly or on a custom calendar.
- 🌐 **Remote backups over SSH.** `user@host:/path` works, with port and key file settings.
- 🔒 **Offline and private.** No account, no telemetry, no network calls of its own.

## Presets

| Preset | What it does |
|---|---|
| **Safe copy** | Copies everything, never deletes, resumes interrupted files |
| **Mirror** | Makes the destination identical to the source (with a deletion safety net) |
| **Snapshots** | Hard-linked history that only stores what changed |
| **Over the internet** | Compressed and resumable for slow links |
| **Fast local drive** | Whole-file copies, best between fast disks |
| **USB stick (FAT/exFAT)** | Drops Linux permissions the stick can't hold |

Presets are only a starting point. Open **Options** to fine-tune, and the exact command is always shown at the bottom of the window, so you can learn rsync as you go.

## Install

> Linux first. A Windows version is planned for v2.

**WiamOX:** a native `wiamox-sync` package is planned (see the roadmap). Until then, build from source.

**From source** (needs Rust, `webkit2gtk-4.1` and `gtk3`):

```bash
git clone https://github.com/wiamoxxx/wiamox-sync.git
cd wiamox-sync
scripts/build-rsync.sh                         # builds the bundled wiamox-rsync (about a minute)
cd src-tauri && cargo build --release          # binary: target/release/wiamox-sync
```

Single-package bundle: `cargo install tauri-cli`, then `NO_STRIP=1 cargo tauri build --bundles deb` (or `appimage`).

## Scheduled and headless runs

Saved backups are plain JSON in `~/.config/wiamox-sync/profiles/`. A schedule becomes a systemd user timer that runs:

```bash
wiamox-sync --run "Documents to USB"
```

## The bundled rsync

`wiamox-rsync` is the official [rsync](https://rsync.samba.org/) 3.5.2, patched only for branding (name, version suffix `-wiamox.1`, and a *Packaged for WiamOX by Wiam Khader* line in `--version` and `--help`).
It is a single static file built against musl, with zstd, lz4, xxhash, ACLs and xattrs. The protocol is untouched, so it works with any rsync 3.x.
Details, patch and build script: [`rsync/`](rsync/README.md).

## Project layout

```
src-tauri/src/catalog.rs   every rsync option, defined once (the UI is generated from it)
src-tauri/src/profile.rs   saved backups and the options-to-command-line builder
src-tauri/src/runner.rs    finds and runs rsync, streams progress and log events
src-tauri/src/schedule.rs  systemd user timers
ui/                        the interface: plain HTML, CSS and JS, no build step
rsync/                     branding patch and licence for the bundled rsync
scripts/build-rsync.sh     reproducible static build of wiamox-rsync
```

## Roadmap

- [x] Linux app with bundled rsync, presets, preview, progress, schedules, SSH
- [ ] Bundled SSH client for fully self-contained remote backups
- [ ] Native package for WiamOX (`wiamox-pkgs`) and AppImage
- [ ] Windows version with scheduling through Task Scheduler (v2)

## License

WiamOX Sync is free software under the **GNU General Public License v3.0 or later**.
The bundled rsync is © 1996-2026 Andrew Tridgell, Wayne Davison and others, also GPLv3 or later (see [`rsync/COPYING`](rsync/COPYING)).
Its source is the pinned upstream release plus [`rsync/patches`](rsync/patches), built by [`scripts/build-rsync.sh`](scripts/build-rsync.sh).

---

<div align="center">

**WiamOX Sync** is part of **[WiamOX](https://wiamox.com)**, an Arch-based Linux distribution.<br>
Created by **Wiam Khader** · [Wiam@wiamox.com](mailto:Wiam@wiamox.com)

<sub>Nightfall palette · <span style="color:#22d3ee">#22d3ee</span> → <span style="color:#60a5fa">#60a5fa</span> → <span style="color:#a78bfa">#a78bfa</span></sub>

</div>
