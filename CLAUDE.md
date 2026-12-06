# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

**WiamOX Sync**: a Tauri 2 (Rust + plain HTML/JS) GUI for rsync, with rsync bundled as a sidecar. A WiamOX app (see `../CLAUDE.md`: Nightfall palette, Wiam Khader branding, offline first). Not a git repo yet. **v1 = Linux only**; Windows is v2.

## Commands

All from `src-tauri/` unless noted.

- `../scripts/build-rsync.sh` (once, ~1 min, needs internet the first time; sources cached in `~/.cache/wiamox-sync/src`, all SHA-256 pinned): builds **wiamox-rsync** into `src-tauri/binaries/wiamox-rsync-<triple>`, which `tauri-build` requires. See `rsync/README.md`.
- `cargo check` / `cargo build`, then run `target/debug/wiamox-sync`. No `tauri-cli` or npm needed.
- Headless run (what scheduled timers call): `wiamox-sync --run <profile-name>`.
- Single-package release: `cargo install tauri-cli` once, then `NO_STRIP=1 cargo tauri build --bundles deb` (the `NO_STRIP` is for CachyOS-style toolchains; `--bundles appimage` also works but downloads tools). The .deb is ~2.6 MB and has no dependencies beyond the system webview libs.
- No tests yet. Profiles live in `$XDG_CONFIG_HOME/wiamox-sync/profiles/*.json`; point `XDG_CONFIG_HOME` at a temp dir when testing.

## Architecture

- **`src/catalog.rs` is the single source of truth for rsync options.** The UI is generated from it (`catalog` command) and `profile::build_args` turns saved choices into argv, so adding an option is one line in `CATALOG`. Kinds: Flag, Text, Number, Path, List (repeated `--flag=value`), Radio (value is the full flag).
- `src/profile.rs`: `Profile` model, JSON storage, `build_args`. The SSH panel becomes `-e "ssh -p … -i … -o BatchMode=yes"` unless the user sets `rsh` themselves. Dry run adds `--dry-run --itemize-changes`.
- `src/runner.rs`: locates rsync (`wiamox-rsync` next to the exe, then `$WIAMOX_RSYNC`, then system `rsync`; the UI warns when not bundled), spawns it, splits stdout/stderr on `\r` and `\n`, parses `--info=progress2` lines into `Progress` events, emits `run-event` to the UI. One run at a time (`State`).
- `src/schedule.rs`: Linux systemd **user** timer and service per profile (`wiamox-sync-<slug>`), `ExecStart=wiamox-sync --run <name>`. Other OSes return an error (v2).
- `ui/`: no build step (`withGlobalTauri`). `app.js` keeps one `profile` object as the whole state; the footer command preview comes from the Rust `command_preview`, so GUI and runner never diverge.

## Gotchas

- **wiamox-rsync = official rsync 3.5.2 + `rsync/patches/0001-wiamox-branding.patch`, static against musl.** musl is built by the script because a static glibc binary crashes in user/group lookups (NSS) on other systems (seen with `-g`). Do not switch it back to glibc. Keep the branding patch applying cleanly when bumping rsync.
- The system `ssh` is still used for remote backups (not bundled), and the remote machine needs its own rsync.

- The sidecar is named `wiamox-rsync`, not `rsync`, so a `.deb` does not collide with the distro's rsync.
- Machine flags (`--info=progress2 --no-human-readable --outbuf=L`) are added only for real runs, not to the displayed command.
- Windows v2 needs a Windows rsync (Cygwin/MSYS2 build) and an ssh bundled the same way.
- rsync is GPLv3: this app is GPL-3.0-or-later and must carry a source offer for the bundled rsync (same open item as woxbrowser).
