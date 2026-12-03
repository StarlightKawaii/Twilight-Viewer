import importlib.util
from pathlib import Path
import struct
import unittest
from unittest import mock
import tempfile
import zlib

ROOT = Path(__file__).resolve().parents[1]


def load(name):
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools" / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class SourcePreparationTests(unittest.TestCase):
    def test_patch_digest_ignores_mac_metadata_but_checks_source(self):
        mod = load("prepare_source")
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for name in ("overlay", "assets", "tools"):
                (root / name).mkdir()
            source = root / "overlay" / "pointer.rs"
            source.write_text("original")
            with mock.patch.object(mod, "ROOT", root), mock.patch.object(
                mod, "__file__", str(root / "tools" / "prepare_source.py")
            ):
                original = mod.patch_digest()
                for name in ("overlay", "assets"):
                    (root / name / "._metadata").write_bytes(b"macOS metadata")
                self.assertEqual(mod.patch_digest(), original)
                source.write_text("changed")
                self.assertNotEqual(mod.patch_digest(), original)

    def test_changed_upstream_anchor_is_refused(self):
        mod = load("prepare_source")
        with self.assertRaises(ValueError):
            mod.once("unrelated code", "known anchor", "new code", "app.rs")
        with self.assertRaises(ValueError):
            mod.once("anchor anchor", "anchor", "new", "app.rs")

    def test_icon_is_a_square_rgba_png(self):
        mod = load("brand_icon")
        image = mod.png(64)
        self.assertEqual(image[:8], b"\x89PNG\r\n\x1a\n")
        self.assertEqual(struct.unpack(">II", image[16:24]), (64, 64))
        self.assertEqual(image[24:26], bytes([8, 6]))


class SceneEvidenceTests(unittest.TestCase):
    def test_a_valid_png_with_a_black_world_is_rejected(self):
        module = load("smoke_image")
        width, height = 400, 300
        def chunk(kind, body):
            return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind+body))
        header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
        pixels = (b"\0" + b"\0" * width * 3) * height
        image = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(pixels)) + chunk(b"IEND", b"")
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "black.png"
            path.write_bytes(image)
            with self.assertRaisesRegex(ValueError, "black"):
                module.check_scene(path)


if __name__ == "__main__":
    unittest.main()
