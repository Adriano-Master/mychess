#!/usr/bin/env python3
"""Builds the multi-resolution Windows icon from the PNG files of the app.

Usage: make_ico.py [ICON_DIR [OUTPUT]]

ICON_DIR defaults to assets/brand/icon and OUTPUT to ICON_DIR/mychess.ico. The
sizes are 16, 32, 48, 64, 128 and 256 pixels. Every image is embedded as the
PNG file itself (the "PNG-compressed" ICO of Windows Vista and later, which
Explorer, the taskbar and NSIS read), so no image library is needed and the
output is reproducible byte for byte.
"""
import os
import struct
import sys

SIZES = (16, 32, 48, 64, 128, 256)
PNG_MAGIC = b"\x89PNG\r\n\x1a\n"


def png_side(data):
    """Width and height from the IHDR chunk; raises ValueError if not a PNG."""
    if data[:8] != PNG_MAGIC or data[12:16] != b"IHDR":
        raise ValueError("not a PNG file")
    return struct.unpack(">II", data[16:24])


def build_ico(images):
    """`images` is a list of PNG byte strings, each square and at most 256 px."""
    header = struct.pack("<HHH", 0, 1, len(images))
    offset = 6 + 16 * len(images)
    entries, blobs = b"", b""
    for data in images:
        width, height = png_side(data)
        if width != height or not 1 <= width <= 256:
            raise ValueError(f"unsupported icon size {width}x{height}")
        side = 0 if width == 256 else width  # 0 means 256 in the directory
        entries += struct.pack("<BBBBHHII", side, side, 0, 0, 1, 32, len(data), offset)
        blobs += data
        offset += len(data)
    return header + entries + blobs


def main():
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    icon_dir = sys.argv[1] if len(sys.argv) > 1 else os.path.join(root, "assets", "brand", "icon")
    output = sys.argv[2] if len(sys.argv) > 2 else os.path.join(icon_dir, "mychess.ico")
    images = []
    for size in SIZES:
        with open(os.path.join(icon_dir, f"mychess-{size}.png"), "rb") as fh:
            data = fh.read()
        if png_side(data) != (size, size):
            raise SystemExit(f"mychess-{size}.png is not {size}x{size}")
        images.append(data)
    with open(output, "wb") as fh:
        fh.write(build_ico(images))


if __name__ == "__main__":
    main()
