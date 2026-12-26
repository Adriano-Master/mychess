"""Tests of the Linux package builders: seeds, .deb, AppDir. Standard library
only; nothing touches the real home folder (everything is in a temp dir)."""
import hashlib
import io
import lzma
import os
import subprocess
import sys
import tarfile
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
PKG = os.path.dirname(HERE)
sys.path[:0] = [PKG, os.path.join(PKG, "linux")]

import make_deb  # noqa: E402
import make_seeds  # noqa: E402
import stage_fhs  # noqa: E402


def write(path, data=b"x", mode=None):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as fh:
        fh.write(data)
    if mode:
        os.chmod(path, mode)


def fake_book(cli, base, book):
    write(book, b"\x00" * 32)


class SeedsTest(unittest.TestCase):
    def test_seeds_have_no_stockfish_and_the_manifest_matches_the_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = os.path.join(tmp, "in", "Carlsen")
            for ext in ("si4", "sg4", "sn4"):
                write(f"{base}.{ext}", ext.encode() * 10)
            out = os.path.join(tmp, "seeds")
            text = make_seeds.build_seeds(out, base, "cli", make_book=fake_book)
            self.assertNotIn("stockfish", text.lower())
            self.assertIn('id = "exemplo"', text)
            self.assertIn('dest = "Databases"', text)
            self.assertIn('dest = "Books"', text)
            self.assertEqual(sorted(os.listdir(out)), ["book", "exemplo", "manifest.toml"])
            # every file in the manifest exists with the size it announces
            import tomllib
            manifest = tomllib.loads(text)
            self.assertEqual(manifest["format"], 1)
            for seed in manifest["seed"]:
                for entry in seed["file"]:
                    path = os.path.join(out, seed["source"], entry["name"])
                    self.assertEqual(os.path.getsize(path), entry["size"], path)
                    self.assertNotIn("/", entry["name"])

    def test_a_missing_base_stops_with_a_message(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(SystemExit):
                make_seeds.build_seeds(os.path.join(tmp, "o"), os.path.join(tmp, "none"), "cli", make_book=fake_book)


def package_dir(tmp):
    pkg = os.path.join(tmp, "pkg")
    write(os.path.join(pkg, "mychess"), b"\x7fELF", 0o755)
    write(os.path.join(pkg, "share", "applications", "mychess.desktop"), b"[Desktop Entry]\n")
    write(os.path.join(pkg, "share", "icons", "hicolor", "256x256", "apps", "mychess.png"), b"png")
    write(os.path.join(pkg, "share", "mychess", "seeds", "manifest.toml"), b"format = 1\n")
    write(os.path.join(pkg, "LICENSE"), b"GPL")
    write(os.path.join(pkg, "LEIA-ME.txt"), b"read me")
    return pkg


def read_ar(path):
    with open(path, "rb") as fh:
        data = fh.read()
    assert data[:8] == b"!<arch>\n"
    members, pos = [], 8
    while pos < len(data):
        header = data[pos : pos + 60]
        assert header[58:60] == b"`\n", header
        name = header[:16].decode().strip()
        size = int(header[48:58])
        members.append((name, data[pos + 60 : pos + 60 + size]))
        pos += 60 + size + (size % 2)
    return members


class DebTest(unittest.TestCase):
    def test_the_deb_has_the_three_members_and_the_files_in_usr(self):
        with tempfile.TemporaryDirectory() as tmp:
            tree = os.path.join(tmp, "tree")
            stage_fhs.stage_deb(package_dir(tmp), tree)
            out = os.path.join(tmp, "mychess.deb")
            make_deb.build_deb(tree, out, "0.1.0-alpha", libc_min="2.39")
            members = read_ar(out)
            self.assertEqual([n for n, _ in members], ["debian-binary", "control.tar.xz", "data.tar.xz"])
            self.assertEqual(members[0][1], b"2.0\n")
            control_tar = tarfile.open(fileobj=io.BytesIO(lzma.decompress(members[1][1])))
            control = control_tar.extractfile("./control").read().decode()
            self.assertIn("Package: mychess\n", control)
            self.assertIn("Version: 0.1.0~alpha\n", control)
            self.assertIn("Depends: libc6 (>= 2.39)", control)
            self.assertIn("Architecture: amd64\n", control)
            self.assertNotIn("carries the Stockfish", control)
            data = tarfile.open(fileobj=io.BytesIO(lzma.decompress(members[2][1])))
            names = data.getnames()
            for want in ("./usr/bin/mychess", "./usr/share/applications/mychess.desktop",
                         "./usr/share/mychess/seeds/manifest.toml", "./usr/share/doc/mychess/copyright"):
                self.assertIn(want, names)
            self.assertEqual(data.getmember("./usr/bin/mychess").mode, 0o755)
            self.assertEqual(data.getmember("./usr/share/mychess/seeds/manifest.toml").mode, 0o644)
            self.assertTrue(all(m.uid == 0 and m.gid == 0 for m in data.getmembers()))
            # md5sums covers every file and matches the content
            md5 = control_tar.extractfile("./md5sums").read().decode().splitlines()
            listed = {line.split("  ", 1)[1]: line.split("  ", 1)[0] for line in md5}
            files = [m for m in data.getmembers() if m.isfile()]
            self.assertEqual(len(listed), len(files))
            for m in files:
                digest = hashlib.md5(data.extractfile(m).read(), usedforsecurity=False).hexdigest()
                self.assertEqual(listed[m.name[2:]], digest, m.name)

    def test_the_build_is_reproducible(self):
        with tempfile.TemporaryDirectory() as tmp:
            tree = os.path.join(tmp, "tree")
            stage_fhs.stage_deb(package_dir(tmp), tree)
            a, b = os.path.join(tmp, "a.deb"), os.path.join(tmp, "b.deb")
            make_deb.build_deb(tree, a, "1.0")
            make_deb.build_deb(tree, b, "1.0")
            with open(a, "rb") as fa, open(b, "rb") as fb:
                self.assertEqual(fa.read(), fb.read())

    def test_a_tree_without_the_program_is_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            write(os.path.join(tmp, "tree", "usr", "share", "x"), b"x")
            with self.assertRaises(SystemExit):
                make_deb.build_deb(os.path.join(tmp, "tree"), os.path.join(tmp, "o.deb"), "1")

    def test_pre_release_versions_use_a_tilde(self):
        self.assertEqual(make_deb.deb_version("0.1.0-alpha"), "0.1.0~alpha")
        self.assertEqual(make_deb.deb_version("1.2.3"), "1.2.3")


class AppDirTest(unittest.TestCase):
    def test_the_appdir_has_apprun_desktop_icon_and_the_seeds_next_to_the_program(self):
        with tempfile.TemporaryDirectory() as tmp:
            appdir = os.path.join(tmp, "AppDir")
            stage_fhs.stage_appdir(package_dir(tmp), appdir)
            apprun = os.path.join(appdir, "AppRun")
            self.assertTrue(os.access(apprun, os.X_OK))
            for rel in ("mychess.desktop", "mychess.png", ".DirIcon", "usr/bin/mychess",
                        "usr/share/mychess/seeds/manifest.toml"):
                self.assertTrue(os.path.exists(os.path.join(appdir, rel)), rel)
            # The seeds are where the program looks for them: <exe dir>/../share/mychess/seeds.
            exe_dir = os.path.join(appdir, "usr", "bin")
            self.assertTrue(os.path.isfile(os.path.join(exe_dir, "..", "share", "mychess", "seeds", "manifest.toml")))

    def test_apprun_starts_the_program_with_the_arguments(self):
        with tempfile.TemporaryDirectory() as tmp:
            pkg = package_dir(tmp)
            write(os.path.join(pkg, "mychess"), b"#!/bin/sh\nprintf '%s|' \"$@\"\n", 0o755)
            appdir = os.path.join(tmp, "AppDir")
            stage_fhs.stage_appdir(pkg, appdir)
            result = subprocess.run([os.path.join(appdir, "AppRun"), "a b", "c"], capture_output=True, text=True, check=True)
            self.assertEqual(result.stdout, "a b|c|")


if __name__ == "__main__":
    unittest.main()
