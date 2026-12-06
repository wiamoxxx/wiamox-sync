#!/usr/bin/env bash
# Build wiamox-rsync: rsync from the official source, WiamOX branding patch applied,
# fully static (no shared libs, runs on any x86-64 Linux), with zstd, lz4, xxhash,
# ACL and xattr support. Output: src-tauri/binaries/wiamox-rsync-<target-triple>
# Uses musl (built here first) instead of glibc: a static glibc binary crashes in
# user/group lookups (NSS) on other systems; musl reads /etc/passwd and /etc/group itself.
# Needs: gcc, make, curl, patch, tar, kernel headers in /usr/include/linux.
# Downloads are cached in ~/.cache/wiamox-sync/src and checked against pinned SHA-256 sums.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
triple=$(rustc -vV | sed -n 's/^host: //p')
out="$here/src-tauri/binaries/wiamox-rsync-$triple"
cache=${XDG_CACHE_HOME:-$HOME/.cache}/wiamox-sync/src
mkdir -p "$cache" "$(dirname "$out")"

declare -A URL SHA
URL[rsync]=https://download.samba.org/pub/rsync/src/rsync-3.5.2.tar.gz
SHA[rsync]=a10d591825251e070f74c98df3daad195def4ed81b4a2de16169026aea33f6c8   # signed release tarball
URL[musl]=https://musl.libc.org/releases/musl-1.2.5.tar.gz
SHA[musl]=a9a118bbe84d8764da0ea0d28b3ab3fae8477fc7e4085d90102b8596fc7c75e4
URL[xxhash]=https://github.com/Cyan4973/xxHash/archive/refs/tags/v0.8.3.tar.gz
SHA[xxhash]=aae608dfe8213dfd05d909a57718ef82f30722c392344583d3f39050c7f29a80
URL[lz4]=https://github.com/lz4/lz4/releases/download/v1.10.0/lz4-1.10.0.tar.gz
SHA[lz4]=537512904744b35e232912055ccf8ec66d768639ff3abe5788d90d792ec5f48b
URL[zstd]=https://github.com/facebook/zstd/releases/download/v1.5.7/zstd-1.5.7.tar.gz
SHA[zstd]=eb33e51f49a15e023950cd7825ca74a4a2b43db8354825ac24fc1b7ee09e6fa3
URL[attr]=https://download.savannah.nongnu.org/releases/attr/attr-2.5.2.tar.gz
SHA[attr]=39bf67452fa41d0948c2197601053f48b3d78a029389734332a6309a680c6c87
URL[acl]=https://download.savannah.nongnu.org/releases/acl/acl-2.3.2.tar.gz
SHA[acl]=5f2bdbad629707aa7d85c623f994aa8a1d2dec55a73de5205bac0bf6058a2f7c

fetch() { # name -> prints tarball path
  local f="$cache/$1-$(basename "${URL[$1]}")"
  if [[ ! -f $f ]]; then curl -fsSL --retry 3 -o "$f.part" "${URL[$1]}" && mv "$f.part" "$f"; fi
  echo "${SHA[$1]}  $f" | sha256sum -c --quiet - || { echo "checksum mismatch: $1" >&2; rm -f "$f"; exit 1; }
  echo "$f"
}

w=$(mktemp -d); trap 'rm -rf "$w"' EXIT
P=$w/prefix; mkdir -p "$P"
unset CFLAGS CXXFLAGS LDFLAGS CPPFLAGS RUSTFLAGS   # no -march=native: must run on any CPU
jobs=$(nproc)

unpack() { mkdir "$w/$1" && tar -C "$w/$1" --strip-components=1 -xf "$(fetch "$1")"; }

echo "== musl"; unpack musl; M=$w/musl-root
(cd "$w/musl" && ./configure --prefix="$M" --disable-shared >/dev/null && make -j"$jobs" >/dev/null && make install >/dev/null)
for d in linux asm asm-generic; do ln -s "/usr/include/$d" "$M/include/$d"; done   # kernel headers
export CC="$M/bin/musl-gcc" CFLAGS="-O2 -fPIC" PKG_CONFIG_PATH="$P/lib/pkgconfig"

echo "== xxhash"; unpack xxhash; make -C "$w/xxhash" -j"$jobs" CC="$CC" PREFIX="$P" libxxhash.a >/dev/null
make -C "$w/xxhash" CC="$CC" PREFIX="$P" install >/dev/null
echo "== lz4";    unpack lz4;    make -C "$w/lz4/lib" -j"$jobs" CC="$CC" PREFIX="$P" BUILD_SHARED=no install >/dev/null
echo "== zstd";   unpack zstd;   make -C "$w/zstd/lib" -j"$jobs" CC="$CC" PREFIX="$P" install-static install-includes install-pc >/dev/null
for d in attr acl; do
  echo "== $d"; unpack $d
  (cd "$w/$d" && ./configure --prefix="$P" --disable-shared --enable-static \
     CFLAGS="$CFLAGS -include libgen.h" CPPFLAGS="-I$P/include" LDFLAGS="-static -L$P/lib" >/dev/null && make -j"$jobs" >/dev/null && make install >/dev/null)
done

echo "== rsync (WiamOX edition)"; unpack rsync
cd "$w/rsync"
for p in "$here"/rsync/patches/*.patch; do patch -p1 -s < "$p"; done
./configure --disable-openssl --disable-md2man --disable-idn --enable-acl-support --enable-xattr-support \
  CPPFLAGS="-I$P/include" LDFLAGS="-static -L$P/lib" >"$w/configure.log" 2>&1 \
  || { tail -40 "$w/configure.log" >&2; tail -60 config.log >&2; cp config.log /tmp/rsync-config.log; exit 1; }
make -j"$jobs" >/dev/null
strip rsync
install -m755 rsync "$out"

echo "== check"
file "$out" | grep -Eq "statically linked|static-pie linked" || { echo "NOT static" >&2; exit 1; }
"$out" --version | head -4
echo "-> $out ($(du -h "$out" | cut -f1))"
