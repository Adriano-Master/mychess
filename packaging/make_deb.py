#!/usr/bin/env python3
"""Builds a .deb without dpkg-deb (an `ar` archive of three members).

Usage: make_deb.py TREE OUTPUT --version V [--libc-min 2.39] [--arch amd64]

TREE holds the files as they will be installed (`usr/bin/mychess`, `usr/share/...`).
Layout: `debian-binary` ("2.0"), `control.tar.xz` (control, md5sums) and
`data.tar.xz`. Reproducible (sorted entries, fixed dates and owners). Needs no
dpkg, fakeroot or root. The `postinst`/`postrm` are not needed: dpkg triggers
refresh the MIME, desktop and icon caches for the paths under /usr/share.
"""
import argparse
import hashlib
import io
import lzma
import os
import sys
import tarfile

EPOCH = int(os.environ.get("SOURCE_DATE_EPOCH", "1767225600"))  # 2026-01-01
MAINTAINER = "MyChess project <mychess@users.noreply.github.com>"
HOMEPAGE = "https://github.com/Adriano-Master/mychess"
DESCRIPTION = """\
 Chess database and analysis program (a Scid vs PC reimplementation).
 MyChess opens and edits SI4 databases, reads and writes PGN and EPD, searches
 games, shows opening trees and statistics and analyses with UCI and XBoard
 engines. The package carries an example database and an opening book, copied
 to ~/MyChess on the first run (nothing is overwritten). No engine is included:
 the program offers to download Stockfish when the user asks."""


def deb_version(version):
    """`0.1.0-alpha` -> `0.1.0~alpha` (a pre-release sorts before the release)."""
    return version.replace("-", "~", 1)


def walk(tree):
    """Sorted (relative path, is_dir) of everything under `tree`."""
    out = []
    for base, dirs, files in os.walk(tree):
        dirs.sort()
        rel = os.path.relpath(base, tree)
        if rel != ".":
            out.append((rel, True))
        for name in sorted(files):
            out.append((os.path.normpath(os.path.join(rel, name)), False))
    return sorted(out)


def file_mode(rel, is_dir):
    if is_dir or rel == os.path.join("usr", "bin", "mychess"):
        return 0o755
    return 0o644


def tar_bytes(members, read):
    """members: list of (name, mode, is_dir, size|None); read(name) -> bytes-like file object."""
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w", format=tarfile.GNU_FORMAT) as tar:
        for name, mode, is_dir, size in members:
            info = tarfile.TarInfo(name)
            info.mtime = EPOCH
            info.uid = info.gid = 0
            info.uname = info.gname = "root"
            info.mode = mode
            if is_dir:
                info.type = tarfile.DIRTYPE
                tar.addfile(info)
            else:
                info.size = size
                with read(name) as fh:
                    tar.addfile(info, fh)
    return buf.getvalue()


def xz(data):
    return lzma.compress(data, format=lzma.FORMAT_XZ, check=lzma.CHECK_CRC64, preset=6)


def ar_member(name, data):
    header = (
        f"{name:<16}{EPOCH:<12}{0:<6}{0:<6}{'100644':<8}{len(data):<10}`\n"
    ).encode("ascii")
    assert len(header) == 60, name
    return header + data + (b"\n" if len(data) % 2 else b"")


def control_text(version, installed_kb, depends, arch):
    return (
        "Package: mychess\n"
        f"Version: {deb_version(version)}\n"
        "Section: games\n"
        "Priority: optional\n"
        f"Architecture: {arch}\n"
        f"Installed-Size: {installed_kb}\n"
        f"Depends: {depends}\n"
        "Recommends: libvulkan1, mesa-vulkan-drivers, xdg-desktop-portal\n"
        f"Maintainer: {MAINTAINER}\n"
        f"Homepage: {HOMEPAGE}\n"
        "Description: Chess database and analysis program\n"
        f"{DESCRIPTION}\n"
    )


def build_deb(tree, output, version, libc_min=None, arch="amd64"):
    items = walk(tree)
    if not any(rel == os.path.join("usr", "bin", "mychess") for rel, _ in items):
        raise SystemExit(f"make_deb: {tree}/usr/bin/mychess not found")
    md5 = []
    total = 0
    members = [("./", 0o755, True, None)]
    for rel, is_dir in items:
        name = "./" + rel.replace(os.sep, "/")
        if is_dir:
            members.append((name, 0o755, True, None))
            continue
        full = os.path.join(tree, rel)
        size = os.path.getsize(full)
        total += size
        members.append((name, file_mode(rel, False), False, size))
        digest = hashlib.md5(usedforsecurity=False)
        with open(full, "rb") as fh:
            for chunk in iter(lambda: fh.read(1 << 20), b""):
                digest.update(chunk)
        md5.append(f"{digest.hexdigest()}  {rel.replace(os.sep, '/')}\n")
    libc = f"libc6 (>= {libc_min})" if libc_min else "libc6"
    depends = f"{libc}, libgcc-s1, libasound2t64 | libasound2"
    control = control_text(version, (total + 1023) // 1024, depends, arch).encode()
    md5sums = "".join(md5).encode()
    ctl_members = [("./", 0o755, True, None), ("./control", 0o644, False, len(control)),
                   ("./md5sums", 0o644, False, len(md5sums))]
    blobs = {"./control": control, "./md5sums": md5sums}
    control_tar = xz(tar_bytes(ctl_members, lambda n: io.BytesIO(blobs[n])))
    data_tar = xz(tar_bytes(members, lambda n: open(os.path.join(tree, n[2:]), "rb")))
    with open(output, "wb") as out:
        out.write(b"!<arch>\n")
        out.write(ar_member("debian-binary", b"2.0\n"))
        out.write(ar_member("control.tar.xz", control_tar))
        out.write(ar_member("data.tar.xz", data_tar))


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("tree")
    parser.add_argument("output")
    parser.add_argument("--version", required=True)
    parser.add_argument("--libc-min")
    parser.add_argument("--arch", default="amd64")
    args = parser.parse_args(argv)
    build_deb(args.tree, args.output, args.version, args.libc_min, args.arch)


if __name__ == "__main__":
    sys.exit(main())
