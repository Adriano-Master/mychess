#!/usr/bin/env bash
# Builds an AppImage from an AppDir (see linux/stage_fhs.py appdir).
#
#   packaging/make_appimage.sh APPDIR OUTPUT.AppImage
#
# The squashfs and the runtime come from `appimagetool`, the only part of the
# packaging that is not in this repository. It is looked up in this order:
#   1. $APPIMAGETOOL (path to the executable)
#   2. `appimagetool` in PATH
#   3. only with APPIMAGETOOL_DOWNLOAD=1: the pinned official release is
#      downloaded to packaging/work/tools/ and checked against a SHA-256
# Without any of them the script stops and says so (no silent download).
# It runs with --appimage-extract-and-run, so FUSE is not needed. No sudo.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APPDIR="${1:?usage: $0 APPDIR OUTPUT.AppImage}"
OUTPUT="${2:?usage: $0 APPDIR OUTPUT.AppImage}"

# The release "continuous" of github.com/AppImage/appimagetool is rolling: the
# digest below is of the file used for the alpha packages. If GitHub replaced
# it, the check fails and the pin has to be updated on purpose.
TOOL_URL="https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage"
TOOL_SHA256="e8c1169c4af66c3184d7ee110713d4be04befe671fa358e2c1591ee840553b03"

die() { echo "make_appimage: $*" >&2; exit 1; }

tool="${APPIMAGETOOL:-}"
[ -n "$tool" ] || tool="$(command -v appimagetool || true)"
if [ -z "$tool" ]; then
  [ "${APPIMAGETOOL_DOWNLOAD:-0}" = 1 ] || die "appimagetool not found. Install it, set APPIMAGETOOL=/path, or run again with APPIMAGETOOL_DOWNLOAD=1 to fetch the pinned release (needs network)."
  tool="$ROOT/packaging/work/tools/appimagetool-x86_64.AppImage"
  if [ ! -x "$tool" ]; then
    mkdir -p "$(dirname "$tool")"
    curl -fsSL --retry 3 -o "$tool.part" "$TOOL_URL" || die "download failed: $TOOL_URL"
    got="$(sha256sum "$tool.part" | cut -d' ' -f1)"
    [ "$got" = "$TOOL_SHA256" ] || { rm -f "$tool.part"; die "appimagetool SHA-256 differs from the pinned one ($got); update TOOL_SHA256 after checking the release"; }
    mv "$tool.part" "$tool"
    chmod 755 "$tool"
  fi
fi

[ -x "$APPDIR/AppRun" ] || die "$APPDIR/AppRun not found (run stage_fhs.py appdir)"
rm -f "$OUTPUT"
ARCH=x86_64 "$tool" --appimage-extract-and-run --no-appstream "$APPDIR" "$OUTPUT"
[ -f "$OUTPUT" ] || die "appimagetool did not produce $OUTPUT"
chmod 755 "$OUTPUT"
