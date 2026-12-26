---
name: distribution-linux-lessons
description: M9-4 Linux packaging and engine download - traps found (bash tilde, glibc of the build host, tar parsing, ring for SHA-256)
metadata:
  type: project
---

- bash `${V/-/~}` expands the tilde to $HOME; put `~` in a variable first (deb file name `0.1.0~alpha`).
- The local build host has glibc 2.44, so a locally built binary/.deb needs `libc6 >= 2.44`; release.yml on ubuntu-latest gives 2.39. Never publish the local build.
- No `mksquashfs`/`dpkg-deb` here: .deb is written in Python (ar + tar.xz), AppImage needs the pinned `appimagetool` (network, SHA-256 in make_appimage.sh).
- SHA-256 without a new crate: `ring::digest` (already in mychess-online); the app reaches it through `mychess_online::download::{Sha256, sha256_file}`.
- Official Stockfish release `sf_19`: tarball hash == GitHub API `digest`; the extracted binary equals the owner's file (0f83d24c...). Tar is PAX; a 60-line reader for one member suffices.
- `cargo fmt --all` touches other agents' files; prefer rustfmt on own files.
- gui lib test `language_table_and_i18n_folders_agree` fails while fr-FR/es-ES (other agent) are untracked and not in the language table.
