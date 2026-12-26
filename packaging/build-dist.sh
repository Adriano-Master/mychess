#!/usr/bin/env bash
# Builds and packs one MyChess release package into dist/.
#
#   packaging/build-dist.sh linux      # MyChess-<ver>-linux-x86_64.tar.gz
#   packaging/build-dist.sh deb        # mychess_<ver>_amd64.deb
#   packaging/build-dist.sh appimage   # MyChess-<ver>-x86_64.AppImage (needs appimagetool)
#   packaging/build-dist.sh linux-all  # the three above, one build
#   packaging/build-dist.sh seeds      # only the seeds (what `cargo xtask seed` does)
#   packaging/build-dist.sh windows    # dist/MyChess-<ver>-windows-x86_64.zip (cross-compiled; unchanged)
#   packaging/build-dist.sh sums       # rewrites SHA256SUMS.txt of the Linux folder
#
# One target per run (the link with fat LTO needs a lot of RAM). The Linux
# packages go to $OUT (default target/dist, NOT the versioned dist/). They do
# not carry the Stockfish engine (the program downloads it on request, see
# crates/mychess-app/src/engine_download); they carry the seeds: an example
# database and an opening book. See packaging/README.md. Environment:
#   VERSION            package version (default: 0.1.0-alpha)
#   OUT                where the Linux packages and SHA256SUMS.txt go
#   DATA_DIR           folder with Carlsen.si4/.sg4/.sn4 (default: "$HOME/chess base";
#                      never modified)
#   SEED_BASE          the database of the seeds, without extension (default $DATA_DIR/Carlsen)
#   SEEDS_DIR          a ready seeds folder (default packaging/work/seeds, built by make_seeds.py)
#   APPIMAGETOOL, APPIMAGETOOL_DOWNLOAD   see make_appimage.sh
#   CARGO_BUILD_JOBS   cargo parallelism (default 3; use 1 if the linker is OOM-killed)
#   CARGO_INCREMENTAL  forced to 0 here
#   CARGO_TARGET_DIR   default target/rel (linux) or target/rel-win (windows)
#   SKIP_BUILD=1       reuse the binary already in CARGO_TARGET_DIR
#   LINUX_GLIBC        glibc version the Linux binary is pinned to, e.g. 2.31
#                      (cross-links with cargo-zigbuild; see packaging/README.md).
#                      Empty: plain `cargo build`, which needs the glibc of the
#                      build host, so the packages only run on hosts as new.
#   ASOUND_LIBDIR      folder with libasound.so, for the pinned build (default:
#                      pkg-config, then ldconfig)
#   WIN_TARGET         Windows triple (default x86_64-pc-windows-gnu)
#   NATIVE_WINDOWS=1   build natively on Windows (MSVC, used by the release
#                      workflow) instead of cross-compiling with cargo-zigbuild
#   (Windows only: NAJDORF_PGN, SF_DIR, DATA_DIR as before)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

VERSION="${VERSION:-0.1.0-alpha}"
DATA_DIR="${DATA_DIR:-$HOME/chess base}"
SF_DIR="${SF_DIR:-$DATA_DIR/Engines/Stockfish}"
NAJDORF_PGN="${NAJDORF_PGN:-SicilianNajdorf6Bg5.pgn}"
WIN_TARGET="${WIN_TARGET:-x86_64-pc-windows-gnu}"
LINUX_TRIPLE="x86_64-unknown-linux-gnu"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
export CARGO_INCREMENTAL=0
WORK="$ROOT/packaging/work"
DIST="$ROOT/dist"
TPL="$ROOT/packaging/templates"

die() { echo "build-dist: $*" >&2; exit 1; }

stage() { # stage <os-label> <exe-path> <exe-name> <triple>
  local label="$1" exe="$2" exe_name="$3" triple="$4"
  local name="MyChess-$VERSION-$label"
  local dir="$WORK/stage-$label/$name"
  [ -f "$exe" ] || die "binary not found: $exe"
  [ -f "$DATA_DIR/Capablanca.si4" ] || die "DATA_DIR does not contain Capablanca.si4: $DATA_DIR"
  local najdorf="$DATA_DIR/Data Base/openings/$NAJDORF_PGN"
  [ -f "$najdorf" ] || die "opening PGN not found: $najdorf"

  rm -rf "$WORK/stage-$label"
  mkdir -p "$dir/MyChess/Databases" "$dir/MyChess/Engine" "$dir/MyChess/Books"
  cp "$exe" "$dir/$exe_name"
  chmod 755 "$dir/$exe_name"
  : > "$dir/portable.flag"
  for b in Capablanca Carlsen; do
    for ext in si4 sg4 sn4; do
      cp "$DATA_DIR/$b.$ext" "$dir/MyChess/Databases/"
    done
  done
  cp "$najdorf" "$dir/MyChess/Databases/"
  cp "$TPL/Databases-LEIA-ME.txt" "$dir/MyChess/Databases/LEIA-ME.txt"
  cp "$TPL/Engine-LEIA-ME.txt" "$dir/MyChess/Engine/LEIA-ME.txt"
  cp "$TPL/Books-LEIA-ME.txt" "$dir/MyChess/Books/LEIA-ME.txt"
  cp "$TPL/LEIA-ME.txt" "$TPL/CREDITS.md" "$dir/"
  cp "$ROOT/LICENSE" "$dir/LICENSE"
  cp "$ROOT/assets/LICENSES.md" "$dir/LICENSES-ASSETS.md"
  python3 -I "$ROOT/packaging/third_party.py" "$triple" "$dir/LICENSES-THIRD-PARTY.txt"
  echo "$WORK/stage-$label"
}

sums() { # sums [dir]
  (
    cd "${1:-$DIST}"
    shopt -s nullglob
    files=(MyChess-*.tar.gz MyChess-*.zip MyChess-*.AppImage mychess_*.deb)
    sha256sum "${files[@]}" > SHA256SUMS.txt
    cat SHA256SUMS.txt
  )
}

OUT="${OUT:-$ROOT/target/dist}"
SEEDS_DIR="${SEEDS_DIR:-$WORK/seeds}"
SEED_BASE="${SEED_BASE:-$DATA_DIR/Carlsen}"

# The seeds folder: example database + book (make_seeds.py). Needs mychess-cli.
make_seeds() {
  local cli="${MYCHESS_CLI:-}"
  if [ -z "$cli" ]; then
    CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target/rel}" cargo build --locked --release -p mychess-cli
    cli="${CARGO_TARGET_DIR:-$ROOT/target/rel}/release/mychess-cli"
  fi
  python3 -I "$ROOT/packaging/make_seeds.py" --out "$SEEDS_DIR" --base "$SEED_BASE" --cli "$cli"
}

# Folder with libasound.so (the link-time name); only the pinned build needs
# it, because Zig does not search the host's library paths.
asound_libdir() {
  local dir="${ASOUND_LIBDIR:-}"
  [ -n "$dir" ] || dir="$(pkg-config --variable=libdir alsa 2>/dev/null || true)"
  if [ -z "$dir" ] || [ ! -e "$dir/libasound.so" ]; then
    dir="$(ldconfig -p 2>/dev/null | sed -n 's/.*libasound\.so => //p' | head -n 1)"
    dir="${dir%/*}"
  fi
  [ -n "$dir" ] && [ -e "$dir/libasound.so" ] || return 1
  printf '%s\n' "$dir"
}

# Builds mychess with the glibc symbol versions pinned to $LINUX_GLIBC, so the
# program also runs on distributions older than the build host. Without this the
# linker picks the host's newest symbols (on a glibc 2.44 host, libm's
# GLIBC_2.43/2.44 math functions), and the program dies at startup elsewhere
# with "version `GLIBC_2.44' not found". Cross-links with Zig through
# cargo-zigbuild, the same tool the Windows package uses.
build_pinned_glibc() {
  command -v zig >/dev/null 2>&1 || python3 -c 'import ziglang' 2>/dev/null \
    || die "LINUX_GLIBC=$LINUX_GLIBC needs Zig: python3 -m pip install --user ziglang (see packaging/README.md)"
  local libdir
  libdir="$(asound_libdir)" \
    || die "libasound.so not found: install the ALSA development package (libasound2-dev) or set ASOUND_LIBDIR"
  rustup target add "$LINUX_TRIPLE"
  # --allow-shlib-undefined: the host's libasound.so refers to symbols that the
  # older glibc stubs do not have. They are not ours and are resolved at run
  # time against the libasound.so.2 of the machine that runs the program.
  RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=-L$libdir -C link-arg=-Wl,--allow-shlib-undefined" \
    cargo zigbuild --locked --profile dist --target "$LINUX_TRIPLE.$LINUX_GLIBC" -p mychess-gui
}

# Builds the program (unless SKIP_BUILD=1) and the flat folder of the Linux
# package; prints the folder. The deb and the AppImage are derived from it.
stage_linux() {
  export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target/rel}"
  local exe
  if [ -n "${LINUX_GLIBC:-}" ]; then
    exe="$CARGO_TARGET_DIR/$LINUX_TRIPLE/dist/mychess"
    [ "${SKIP_BUILD:-0}" = 1 ] || build_pinned_glibc
  else
    exe="$CARGO_TARGET_DIR/dist/mychess"
    [ "${SKIP_BUILD:-0}" = 1 ] || cargo build --locked --profile dist -p mychess-gui
  fi
  [ -f "$exe" ] || die "binary not found: $exe"
  [ -f "$SEEDS_DIR/manifest.toml" ] || make_seeds >&2
  local name="MyChess-$VERSION-linux-x86_64"
  local dir="$WORK/stage-linux-x86_64/$name"
  rm -rf "$WORK/stage-linux-x86_64"
  mkdir -p "$dir/share/mychess"
  cp "$exe" "$dir/mychess"
  chmod 755 "$dir/mychess"
  # desktop-integration.sh + share/ (launcher, MIME types, icons): D4041-D4046.
  python3 -I "$ROOT/packaging/linux/stage_desktop.py" "$dir"
  cp -al "$SEEDS_DIR" "$dir/share/mychess/seeds" 2>/dev/null || cp -a "$SEEDS_DIR" "$dir/share/mychess/seeds"
  cp "$TPL/linux/LEIA-ME.txt" "$TPL/linux/CREDITS.md" "$dir/"
  cp "$ROOT/LICENSE" "$dir/LICENSE"
  cp "$ROOT/assets/LICENSES.md" "$dir/LICENSES-ASSETS.md"
  python3 -I "$ROOT/packaging/third_party.py" x86_64-unknown-linux-gnu "$dir/LICENSES-THIRD-PARTY.txt"
  echo "$WORK/stage-linux-x86_64"
}

# Highest glibc symbol the program needs (for the Depends of the .deb).
libc_min() {
  objdump -T "$1" 2>/dev/null | grep -o 'GLIBC_[0-9.]*' | sed 's/GLIBC_//' | sort -V | tail -1
}

pack_tar() { python3 -I "$ROOT/packaging/pack.py" tar "$1" "$OUT/MyChess-$VERSION-linux-x86_64.tar.gz"; }

pack_deb() { # pack_deb <stage-parent>
  local pkg="$1/MyChess-$VERSION-linux-x86_64" tree="$WORK/deb-tree" tilde='~'  # a bare ~ would expand to $HOME
  python3 -I "$ROOT/packaging/linux/stage_fhs.py" deb "$pkg" "$tree"
  python3 -I "$ROOT/packaging/make_deb.py" "$tree" "$OUT/mychess_${VERSION/-/$tilde}_amd64.deb" \
    --version "$VERSION" --libc-min "$(libc_min "$pkg/mychess")"
  rm -rf "$tree"
}

pack_appimage() { # pack_appimage <stage-parent>
  local pkg="$1/MyChess-$VERSION-linux-x86_64" appdir="$WORK/AppDir"
  python3 -I "$ROOT/packaging/linux/stage_fhs.py" appdir "$pkg" "$appdir"
  "$ROOT/packaging/make_appimage.sh" "$appdir" "$OUT/MyChess-$VERSION-x86_64.AppImage"
  rm -rf "$appdir"
}

mkdir -p "$DIST" "$WORK"
case "${1:-}" in
  linux|deb|appimage|linux-all)
    mkdir -p "$OUT"
    stagedir="$(stage_linux | tail -1)"
    case "$1" in
      linux) pack_tar "$stagedir" ;;
      deb) pack_deb "$stagedir" ;;
      appimage) pack_appimage "$stagedir" ;;
      linux-all) pack_tar "$stagedir"; pack_deb "$stagedir"; pack_appimage "$stagedir" ;;
    esac
    ls -l "$OUT"
    sums "$OUT"
    exit 0
    ;;
  seeds)
    make_seeds
    exit 0
    ;;
  windows)
    export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target/rel-win}"
    if [ "${NATIVE_WINDOWS:-0}" = 1 ]; then
      WIN_TARGET="$(rustc -vV | sed -n 's/^host: //p')"
      exe="$CARGO_TARGET_DIR/dist/mychess.exe"
      [ "${SKIP_BUILD:-0}" = 1 ] || cargo build --locked --profile dist -p mychess-gui
    else
      exe="$CARGO_TARGET_DIR/$WIN_TARGET/dist/mychess.exe"
      if [ "${SKIP_BUILD:-0}" != 1 ]; then
        rustup target add "$WIN_TARGET"
        cargo zigbuild --locked --profile dist --target "$WIN_TARGET" -p mychess-gui
      fi
    fi
    stagedir="$(stage windows-x86_64 "$exe" mychess.exe "$WIN_TARGET" | tail -1)"
    out="$DIST/MyChess-$VERSION-windows-x86_64.zip"
    python3 -I "$ROOT/packaging/pack.py" zip "$stagedir" "$out"
    ;;
  sums)
    sums
    exit 0
    ;;
  *)
    die "usage: $0 linux|deb|appimage|linux-all|seeds|windows|sums"
    ;;
esac
ls -l "$out"
sums
