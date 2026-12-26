#!/usr/bin/env python3
"""Turns the staged Linux package folder into the trees of the .deb and the AppImage.

Usage:
    stage_fhs.py deb PACKAGE_DIR OUT_DIR       # OUT_DIR/usr/{bin,share} (+ share/doc/mychess)
    stage_fhs.py appdir PACKAGE_DIR OUT_DIR    # OUT_DIR/{AppRun,mychess.desktop,mychess.png,usr/...}

PACKAGE_DIR is the folder of the .tar.gz (build-dist.sh stage): `mychess`,
`share/` (launcher, MIME, AppStream, icons, `share/mychess/seeds/`) and the
license and readme files. Files are hard-linked when the file system allows
(the Stockfish binary is 100 MB), copied otherwise. Standard library only.
"""
import os
import shutil
import sys

DOC_FILES = ("LEIA-ME.txt", "CREDITS.md", "LICENSES-THIRD-PARTY.txt", "LICENSES-ASSETS.md")

APPRUN = """#!/bin/sh
# AppImage entry point: runs the program of this image with the arguments.
here="$(dirname "$(readlink -f "$0")")"
export PATH="$here/usr/bin:$PATH"
exec "$here/usr/bin/mychess" "$@"
"""

COPYRIGHT = """Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: MyChess
Source: https://github.com/Adriano-Master/mychess

Files: *
Copyright: the MyChess authors
License: GPL-3.0+

License: GPL-3.0+
 This program is free software: you can redistribute it and/or modify it under
 the terms of the GNU General Public License as published by the Free Software
 Foundation, either version 3 of the License, or (at your option) any later
 version.
 .
 On Debian systems the full text is in /usr/share/common-licenses/GPL-3 and in
 /usr/share/doc/mychess/LICENSE.

Files: usr/share/mychess/seeds/exemplo/* usr/share/mychess/seeds/book/*
Copyright: see CREDITS.txt in each folder
License: see CREDITS.txt (the origin of the games must be confirmed by the owner)

Stockfish is not part of this package: it is downloaded by the program only
when the user asks for it (GPL-3.0; see CREDITS.md).

The licenses of the libraries linked into the program and of the embedded
sounds, fonts and pieces are in LICENSES-THIRD-PARTY.txt and
LICENSES-ASSETS.md in this folder.
"""


def put(source, target):
    os.makedirs(os.path.dirname(target), exist_ok=True)
    try:
        os.link(source, target)
    except OSError:
        shutil.copy2(source, target)


def put_tree(source, target):
    for base, dirs, files in os.walk(source):
        dirs.sort()
        rel = os.path.relpath(base, source)
        for name in sorted(files):
            put(os.path.join(base, name), os.path.normpath(os.path.join(target, rel, name)))


def stage_deb(package_dir, out):
    usr = os.path.join(out, "usr")
    put(os.path.join(package_dir, "mychess"), os.path.join(usr, "bin", "mychess"))
    put_tree(os.path.join(package_dir, "share"), os.path.join(usr, "share"))
    doc = os.path.join(usr, "share", "doc", "mychess")
    for name in DOC_FILES + ("LICENSE",):
        source = os.path.join(package_dir, name)
        if os.path.isfile(source):
            put(source, os.path.join(doc, name))
    with open(os.path.join(doc, "copyright"), "w", encoding="utf-8", newline="\n") as fh:
        fh.write(COPYRIGHT)


def stage_appdir(package_dir, out):
    stage_deb(package_dir, out)
    apprun = os.path.join(out, "AppRun")
    with open(apprun, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(APPRUN)
    os.chmod(apprun, 0o755)
    share = os.path.join(out, "usr", "share")
    put(os.path.join(share, "applications", "mychess.desktop"), os.path.join(out, "mychess.desktop"))
    icon = os.path.join(share, "icons", "hicolor", "256x256", "apps", "mychess.png")
    put(icon, os.path.join(out, "mychess.png"))
    put(icon, os.path.join(out, ".DirIcon"))


if __name__ == "__main__":
    if len(sys.argv) != 4 or sys.argv[1] not in ("deb", "appdir"):
        raise SystemExit(__doc__)
    target = sys.argv[3]
    shutil.rmtree(target, ignore_errors=True)
    (stage_deb if sys.argv[1] == "deb" else stage_appdir)(sys.argv[2], target)
