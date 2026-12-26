#!/usr/bin/env python3
"""Lays out the desktop-integration files of the Linux package.

Usage: stage_desktop.py PACKAGE_DIR

Creates, inside PACKAGE_DIR (the root folder of the .tar.gz), the `share/` tree
(freedesktop layout) that `desktop-integration.sh` installs per user, and copies
the script next to it:

    desktop-integration.sh
    share/applications/mychess.desktop
    share/metainfo/mychess.metainfo.xml
    share/mime/packages/mychess.xml
    share/icons/hicolor/<N>x<N>/apps/mychess.png   (16 .. 512)
    share/icons/hicolor/scalable/apps/mychess.svg
"""
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
ICON_SIZES = (16, 32, 48, 64, 128, 256, 512)
SCRIPT = "desktop-integration.sh"


def stage(package_dir):
    def put(source, *dest):
        target = os.path.join(package_dir, *dest)
        os.makedirs(os.path.dirname(target), exist_ok=True)
        shutil.copyfile(source, target)

    put(os.path.join(HERE, SCRIPT), SCRIPT)
    put(os.path.join(HERE, "mychess.desktop"), "share", "applications", "mychess.desktop")
    put(os.path.join(HERE, "mychess.metainfo.xml"), "share", "metainfo", "mychess.metainfo.xml")
    put(os.path.join(HERE, "mychess-mime.xml"), "share", "mime", "packages", "mychess.xml")
    brand = os.path.join(ROOT, "assets", "brand")
    for size in ICON_SIZES:
        put(
            os.path.join(brand, "icon", f"mychess-{size}.png"),
            "share", "icons", "hicolor", f"{size}x{size}", "apps", "mychess.png",
        )
    put(os.path.join(brand, "mychess.svg"), "share", "icons", "hicolor", "scalable", "apps", "mychess.svg")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    stage(sys.argv[1])
