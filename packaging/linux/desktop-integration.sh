#!/bin/sh
# Per-user desktop integration of MyChess on Linux (no root needed).
#
#   ./desktop-integration.sh install [--set-default]
#   ./desktop-integration.sh uninstall
#
# `install` copies the launcher, the MIME types (.si4, .epd; .pgn already has a
# type in the freedesktop database), the AppStream file and the icons from the
# `share/` folder next to this script to $XDG_DATA_HOME (default
# ~/.local/share), pointing the launcher at the `mychess` executable that sits
# next to this script. With --set-default it also makes MyChess the default
# program for those types (needs `xdg-mime`). `uninstall` removes exactly what
# `install` wrote, but does NOT undo --set-default: the lines `...=mychess.desktop`
# stay in ~/.config/mimeapps.list (harmless; the desktop ignores a missing file). If the folder of MyChess moves, run `install` again.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
exe="$here/mychess"
data="${XDG_DATA_HOME:-}"
# The XDG specification says a relative XDG_DATA_HOME must be ignored.
case "$data" in /*) ;; *) data="${HOME:?HOME is not set}/.local/share" ;; esac

icon_sizes="16 32 48 64 128 256 512"
mime_types="application/x-chess-scid4 application/vnd.chess-pgn application/x-chess-epd"

say() { printf '%s\n' "$*"; }
die() { printf 'desktop-integration: %s\n' "$*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1; }

refresh_caches() {
  if have update-mime-database; then update-mime-database "$data/mime" >/dev/null 2>&1 || say "warning: update-mime-database failed"; else say "note: update-mime-database not found (types take effect at the next login)"; fi
  if have update-desktop-database; then update-desktop-database "$data/applications" >/dev/null 2>&1 || true; fi
  if have gtk-update-icon-cache && [ -f "$data/icons/hicolor/index.theme" ]; then gtk-update-icon-cache -f -t "$data/icons/hicolor" >/dev/null 2>&1 || true; fi
}

# Writes the launcher with Exec/TryExec pointing at this folder's executable.
write_launcher() {
  case "$exe" in
    *'"'* | *'`'* | *'$'* | *'\'* ) die "the folder path has a quote, backtick, dollar or backslash; move MyChess to another folder" ;;
  esac
  case "$exe" in *'
'*) die "the folder path has a line break" ;; esac
  # Exec is a command line (a literal % is written %%); TryExec is a plain path.
  escaped=$(printf '%s' "$exe" | sed -e 's/%/%%/g' -e 's/[\\&|]/\\&/g')
  plain=$(printf '%s' "$exe" | sed -e 's/[\\&|]/\\&/g')
  out="$data/applications/mychess.desktop"
  mkdir -p "$data/applications"
  sed -e "s|^Exec=mychess |Exec=\"$escaped\" |" -e "s|^TryExec=mychess\$|TryExec=$plain|" \
    "$here/share/applications/mychess.desktop" > "$out.tmp"
  mv "$out.tmp" "$out"
}

install_all() {
  [ -x "$exe" ] || die "executable not found: $exe"
  [ -d "$here/share" ] || die "the share/ folder is missing next to this script"
  write_launcher
  mkdir -p "$data/mime/packages" "$data/metainfo"
  cp "$here/share/mime/packages/mychess.xml" "$data/mime/packages/mychess.xml"
  cp "$here/share/metainfo/mychess.metainfo.xml" "$data/metainfo/mychess.metainfo.xml"
  for s in $icon_sizes; do
    mkdir -p "$data/icons/hicolor/${s}x${s}/apps"
    cp "$here/share/icons/hicolor/${s}x${s}/apps/mychess.png" "$data/icons/hicolor/${s}x${s}/apps/mychess.png"
  done
  mkdir -p "$data/icons/hicolor/scalable/apps"
  cp "$here/share/icons/hicolor/scalable/apps/mychess.svg" "$data/icons/hicolor/scalable/apps/mychess.svg"
  refresh_caches
  if [ "${1:-}" = "--set-default" ]; then
    if have xdg-mime; then
      # shellcheck disable=SC2086
      xdg-mime default mychess.desktop $mime_types || say "warning: xdg-mime failed"
    else
      say "warning: xdg-mime not found; choose MyChess with \"Open with\" in the file manager"
    fi
  fi
  say "MyChess integrated into $data"
}

uninstall_all() {
  rm -f "$data/applications/mychess.desktop" "$data/applications/mychess.desktop.tmp" \
    "$data/mime/packages/mychess.xml" "$data/metainfo/mychess.metainfo.xml" \
    "$data/icons/hicolor/scalable/apps/mychess.svg"
  for s in $icon_sizes; do rm -f "$data/icons/hicolor/${s}x${s}/apps/mychess.png"; done
  refresh_caches
  say "MyChess integration removed from $data (your MyChess folder and data were not touched)"
}

case "${1:-}" in
  install) shift; case "${1:-}" in "" | --set-default) install_all "${1:-}" ;; *) die "unknown option: $1" ;; esac ;;
  uninstall) uninstall_all ;;
  *) say "usage: $0 install [--set-default] | uninstall"; exit 2 ;;
esac
