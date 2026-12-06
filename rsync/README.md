# wiamox-rsync

The rsync inside WiamOX Sync. Built by `../scripts/build-rsync.sh` from the
official, SHA-256-pinned rsync 3.5.2 release plus `patches/*.patch`.

- **What the patch changes:** program name (`wiamox-rsync`), version suffix
  (`3.5.2-wiamox.1`), a "Packaged for WiamOX by Wiam Khader" line in `--version`/`--help`
  (also in `--version --json`), and a "WiamOX edition" section in the man page source.
  No behaviour change; the wire protocol is untouched, so it talks to any rsync 3.x.
- **Static (musl):** one 1.7 MB file, no shared libraries. zstd, lz4, xxhash, ACLs and xattrs
  are built in. Not built in: OpenSSL checksums, IDN, crtimes (not supported on Linux).
- **License:** GPL-3.0-or-later, same as rsync (`COPYING`). Source offer: the pinned upstream
  tarball plus these patches and the build script, all in this repo.
- **Bump:** change the rsync URL/SHA in the script, bump `-wiamox.N` in the patch when only
  the branding changes, then rebuild.
- **Remote side:** over SSH the *other* machine needs its own rsync; this binary only runs here.
