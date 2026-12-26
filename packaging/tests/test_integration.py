"""Tests of the desktop-integration files (Linux .desktop/MIME/script, Windows
ProgIDs and .ico). Run with `cargo xtask packaging` or
`python3 -m unittest discover -s packaging/tests`. Nothing here touches the
real user folders: the install script runs with XDG_DATA_HOME in a temp dir.
"""
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET

HERE = os.path.dirname(os.path.abspath(__file__))
PKG = os.path.dirname(HERE)
ROOT = os.path.dirname(PKG)
LINUX = os.path.join(PKG, "linux")
WINDOWS = os.path.join(PKG, "windows")
sys.path[:0] = [PKG, LINUX]

import make_ico  # noqa: E402
import stage_desktop  # noqa: E402

# The table the whole feature must agree on (spec D4041-D4043).
ASSOCIATIONS = {
    "si4": {"progid": "MyChess.si4", "mime": "application/x-chess-scid4"},
    "pgn": {"progid": "MyChess.pgn", "mime": "application/vnd.chess-pgn"},
    "epd": {"progid": "MyChess.epd", "mime": "application/x-chess-epd"},
}
SHARED_MIME = "{http://www.freedesktop.org/standards/shared-mime-info}"


def read(path):
    with open(path, encoding="utf-8") as fh:
        return fh.read()


def desktop_keys(text):
    keys = {}
    for line in text.splitlines():
        if line and not line.startswith(("#", "[")):
            name, _, value = line.partition("=")
            keys[name] = value
    return keys


class DesktopFile(unittest.TestCase):
    def setUp(self):
        self.text = read(os.path.join(LINUX, "mychess.desktop"))
        self.keys = desktop_keys(self.text)

    def test_required_keys(self):
        self.assertTrue(self.text.startswith("[Desktop Entry]\n"))
        self.assertEqual(self.keys["Type"], "Application")
        self.assertEqual(self.keys["Name"], "MyChess")
        self.assertEqual(self.keys["Exec"], "mychess %F")
        self.assertEqual(self.keys["Icon"], "mychess")
        self.assertEqual(self.keys["Terminal"], "false")
        self.assertIn("Comment[pt_BR]", self.keys)

    def test_lists_end_with_semicolon_and_use_registered_categories(self):
        for key in ("Categories", "MimeType", "Keywords"):
            self.assertTrue(self.keys[key].endswith(";"), key)
        self.assertEqual(self.keys["Categories"], "Game;BoardGame;")

    def test_mime_types_match_the_table_and_aliases(self):
        listed = set(filter(None, self.keys["MimeType"].split(";")))
        self.assertEqual(
            listed,
            {a["mime"] for a in ASSOCIATIONS.values()} | {"application/x-chess-pgn"},
        )

    def test_window_class_is_the_application_id_of_the_gui(self):
        platform = read(os.path.join(ROOT, "crates", "mychess-gui", "src", "platform.rs"))
        app_id = re.search(r'APPLICATION_ID: &str = "([^"]+)"', platform).group(1)
        self.assertEqual(self.keys["StartupWMClass"], app_id)

    @unittest.skipUnless(shutil.which("desktop-file-validate"), "desktop-file-validate not installed")
    def test_passes_desktop_file_validate(self):
        subprocess.run(["desktop-file-validate", os.path.join(LINUX, "mychess.desktop")], check=True)


class MimeXml(unittest.TestCase):
    def setUp(self):
        self.root = ET.parse(os.path.join(LINUX, "mychess-mime.xml")).getroot()
        self.types = {t.get("type"): t for t in self.root.findall(SHARED_MIME + "mime-type")}

    def test_declares_si4_and_epd_only(self):
        self.assertEqual(set(self.types), {"application/x-chess-scid4", "application/x-chess-epd"})

    def test_globs_and_translated_comments(self):
        for mime, ext in (("application/x-chess-scid4", "si4"), ("application/x-chess-epd", "epd")):
            node = self.types[mime]
            self.assertEqual([g.get("pattern") for g in node.findall(SHARED_MIME + "glob")], [f"*.{ext}"])
            langs = {c.get("{http://www.w3.org/XML/1998/namespace}lang") for c in node.findall(SHARED_MIME + "comment")}
            self.assertEqual(langs, {None, "pt-BR"})

    def test_si4_magic_is_the_scid_header(self):
        match = self.types["application/x-chess-scid4"].find(f"{SHARED_MIME}magic/{SHARED_MIME}match")
        self.assertEqual((match.get("type"), match.get("offset"), match.get("value")), ("string", "0", "Scid.si"))
        # The .si3 header has the same prefix; the version at offset 8 (big endian 16 bits) tells them apart.
        version = match.find(SHARED_MIME + "match")
        self.assertEqual((version.get("type"), version.get("offset"), version.get("value")), ("big16", "8", "400"))

    @unittest.skipUnless(shutil.which("update-mime-database"), "update-mime-database not installed")
    def test_compiles_with_update_mime_database(self):
        with tempfile.TemporaryDirectory() as tmp:
            os.makedirs(os.path.join(tmp, "mime", "packages"))
            shutil.copy(os.path.join(LINUX, "mychess-mime.xml"), os.path.join(tmp, "mime", "packages", "mychess.xml"))
            subprocess.run(["update-mime-database", os.path.join(tmp, "mime")], check=True, capture_output=True)
            globs = read(os.path.join(tmp, "mime", "globs2"))
            self.assertIn("application/x-chess-scid4:*.si4", globs)
            self.assertIn("application/x-chess-epd:*.epd", globs)


class Metainfo(unittest.TestCase):
    def test_launchable_and_mediatypes(self):
        root = ET.parse(os.path.join(LINUX, "mychess.metainfo.xml")).getroot()
        self.assertEqual(root.findtext("launchable"), "mychess.desktop")
        self.assertEqual(root.findtext("id"), "mychess")
        self.assertEqual({m.text for m in root.iter("mediatype")}, {a["mime"] for a in ASSOCIATIONS.values()})
        self.assertEqual(root.findtext("project_license"), "GPL-3.0-or-later")


class WindowsAssociations(unittest.TestCase):
    def setUp(self):
        self.text = read(os.path.join(WINDOWS, "file-associations.nsh"))

    def test_one_section_per_extension_with_the_right_description_macro(self):
        calls = re.findall(r'!insertmacro MyChess_Associate "(\w+)"', self.text)
        self.assertEqual(sorted(calls), sorted(ASSOCIATIONS))

    def test_uninstall_disassociates_every_extension(self):
        body = self.text.split("Function un.MyChess_RemoveAssociations", 1)[1]
        removed = re.findall(r'!insertmacro MyChess_Disassociate "(\w+)"', body)
        self.assertEqual(sorted(removed), sorted(ASSOCIATIONS))
        self.assertIn("FunctionEnd", body)

    def test_progids_are_mychess_dot_extension_and_user_scoped(self):
        for ext, info in ASSOCIATIONS.items():
            self.assertEqual(info["progid"], f"MyChess.{ext}")
        self.assertIn('"${MYCHESS_CLASSES}\\MyChess.${EXT}\\shell\\open\\command"', self.text)
        self.assertIn('"${MYCHESS_CLASSES}\\MyChess.${EXT}\\DefaultIcon"', self.text)
        self.assertIn("FriendlyTypeName", self.text)
        self.assertIn("SHChangeNotify(i 0x08000000", self.text)
        self.assertIn("!define MYCHESS_CLASSES \"Software\\Classes\"", self.text)
        # Per user only: no write to HKLM or HKCR.
        self.assertNotRegex(self.text, r"(WriteReg\w+|DeleteReg\w+)(\s+/\w+)?\s+(HKLM|HKCR|SHCTX)")

    def test_open_command_passes_the_file_as_one_quoted_argument(self):
        self.assertIn("""'"$INSTDIR\\${MYCHESS_EXE}" "%1"'""", self.text)

    def test_default_program_is_only_taken_when_empty_and_given_back(self):
        self.assertIn('ReadRegStr $0 HKCU "${MYCHESS_CLASSES}\\.${EXT}" ""', self.text)
        self.assertIn('StrCmp $0 "MyChess.${EXT}" 0 +2', self.text)

    def test_every_extension_has_a_matching_mime_glob(self):
        xml = read(os.path.join(LINUX, "mychess-mime.xml"))
        for ext, info in ASSOCIATIONS.items():
            if info["mime"] in ("application/x-chess-scid4", "application/x-chess-epd"):
                self.assertIn(f'pattern="*.{ext}"', xml)

    def test_balanced_macros_and_sections(self):
        self.assertEqual(self.text.count("!macro "), self.text.count("!macroend"))
        self.assertEqual(len(re.findall(r"^Section\b", self.text, re.M)), self.text.count("SectionEnd"))


class NshEncoding(unittest.TestCase):
    def test_non_ascii_text_requires_a_utf8_bom(self):
        # makensis (Unicode) reads a script without BOM as ANSI: "posições" would be garbled.
        with open(os.path.join(WINDOWS, "file-associations.nsh"), "rb") as fh:
            data = fh.read()
        if any(b > 0x7F for b in data):
            self.assertTrue(data.startswith(b"\xef\xbb\xbf"), "file-associations.nsh needs a UTF-8 BOM")
        data.decode("utf-8")


class IcoFile(unittest.TestCase):
    def setUp(self):
        with open(os.path.join(ROOT, "assets", "brand", "icon", "mychess.ico"), "rb") as fh:
            self.data = fh.read()

    def test_directory_lists_the_six_sizes_as_png(self):
        reserved, kind, count = struct.unpack("<HHH", self.data[:6])
        self.assertEqual((reserved, kind, count), (0, 1, 6))
        sizes = []
        for i in range(count):
            w, h, _, _, _, bpp, size, offset = struct.unpack("<BBBBHHII", self.data[6 + 16 * i : 22 + 16 * i])
            real = 256 if w == 0 else w
            self.assertEqual((w, bpp), (0 if real == 256 else real, 32))
            image = self.data[offset : offset + size]
            self.assertEqual(make_ico.png_side(image), (real, real))
            sizes.append(real)
        self.assertEqual(sizes, [16, 32, 48, 64, 128, 256])

    def test_checked_in_file_is_what_the_generator_makes(self):
        icon_dir = os.path.join(ROOT, "assets", "brand", "icon")
        images = []
        for size in make_ico.SIZES:
            with open(os.path.join(icon_dir, f"mychess-{size}.png"), "rb") as fh:
                images.append(fh.read())
        self.assertEqual(make_ico.build_ico(images), self.data)

    def test_rejects_non_png_and_non_square(self):
        with self.assertRaises(ValueError):
            make_ico.build_ico([b"not a png at all......."])


@unittest.skipUnless(os.name == "posix" and shutil.which("sh"), "needs a POSIX shell")
class LinuxInstallScript(unittest.TestCase):
    folder = "My Chess ção"  # a space and an accent, like a user's "chess base"

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.pkg = os.path.join(self.tmp.name, self.folder, "MyChess-test")
        os.makedirs(self.pkg)
        stage_desktop.stage(self.pkg)
        exe = os.path.join(self.pkg, "mychess")
        with open(exe, "w") as fh:
            fh.write("#!/bin/sh\n")
        os.chmod(exe, 0o755)
        self.data = os.path.join(self.tmp.name, "data")
        self.env = {**os.environ, "XDG_DATA_HOME": self.data, "HOME": self.tmp.name}

    def script(self, *args, pkg=None):
        return subprocess.run(
            ["sh", os.path.join(pkg or self.pkg, "desktop-integration.sh"), *args],
            env=self.env, capture_output=True, text=True,
        )

    def files(self):
        return sorted(
            os.path.relpath(os.path.join(b, f), self.data)
            for b, _, fs in os.walk(self.data) for f in fs
        ) if os.path.isdir(self.data) else []

    def test_stage_layout(self):
        for rel in (
            "desktop-integration.sh",
            "share/applications/mychess.desktop",
            "share/metainfo/mychess.metainfo.xml",
            "share/mime/packages/mychess.xml",
            "share/icons/hicolor/scalable/apps/mychess.svg",
            *(f"share/icons/hicolor/{s}x{s}/apps/mychess.png" for s in stage_desktop.ICON_SIZES),
        ):
            self.assertTrue(os.path.isfile(os.path.join(self.pkg, *rel.split("/"))), rel)

    def test_install_writes_launcher_with_absolute_quoted_exec(self):
        result = self.script("install")
        self.assertEqual(result.returncode, 0, result.stderr)
        desktop = read(os.path.join(self.data, "applications", "mychess.desktop"))
        keys = desktop_keys(desktop)
        exe = os.path.join(self.pkg, "mychess")
        self.assertEqual(keys["Exec"], f'"{exe.replace("%", "%%")}" %F')
        self.assertEqual(keys["TryExec"], exe)
        self.assertTrue(os.path.isfile(os.path.join(self.data, "mime", "packages", "mychess.xml")))
        self.assertTrue(os.path.isfile(os.path.join(self.data, "icons", "hicolor", "256x256", "apps", "mychess.png")))
        if shutil.which("desktop-file-validate"):
            subprocess.run(["desktop-file-validate", os.path.join(self.data, "applications", "mychess.desktop")], check=True)

    def test_install_twice_then_uninstall_leaves_no_file(self):
        self.assertEqual(self.script("install").returncode, 0)
        self.assertEqual(self.script("install").returncode, 0)
        self.assertEqual(self.script("uninstall").returncode, 0)
        leftovers = [f for f in self.files() if "mychess" in f.lower()]
        self.assertEqual(leftovers, [])
        # The program folder itself is never touched.
        self.assertTrue(os.path.isfile(os.path.join(self.pkg, "mychess")))

    def test_relative_xdg_data_home_is_ignored(self):
        self.env["XDG_DATA_HOME"] = "relative/dir"
        cwd = os.path.join(self.tmp.name, "cwd")
        os.makedirs(cwd)
        result = subprocess.run(
            ["sh", os.path.join(self.pkg, "desktop-integration.sh"), "install"],
            env=self.env, capture_output=True, text=True, cwd=cwd,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(os.listdir(cwd), [])
        self.assertTrue(os.path.isfile(os.path.join(self.tmp.name, ".local", "share", "applications", "mychess.desktop")))

    def test_uninstall_without_install_is_harmless(self):
        self.assertEqual(self.script("uninstall").returncode, 0)

    def test_refuses_a_path_the_desktop_format_cannot_quote_safely(self):
        bad = os.path.join(self.tmp.name, "a$b")
        shutil.copytree(self.pkg, bad)
        result = self.script("install", pkg=bad)
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(os.path.exists(os.path.join(self.data, "applications", "mychess.desktop")))

    def test_missing_executable_and_unknown_option(self):
        os.remove(os.path.join(self.pkg, "mychess"))
        self.assertNotEqual(self.script("install").returncode, 0)
        self.assertEqual(self.script("frobnicate").returncode, 2)
        self.assertNotEqual(self.script("install", "--nope").returncode, 0)


@unittest.skipUnless(os.name == "posix" and shutil.which("sh"), "needs a POSIX shell")
class LinuxInstallScriptHardPath(LinuxInstallScript):
    """The same tests in a folder full of characters that sed and Exec must escape."""

    folder = "a%b&c|d'e"


if __name__ == "__main__":
    unittest.main()
