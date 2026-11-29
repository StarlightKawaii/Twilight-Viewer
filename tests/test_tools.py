import importlib.util
from pathlib import Path
import struct
import unittest

ROOT = Path(__file__).resolve().parents[1]


def load(name):
    spec = importlib.util.spec_from_file_location(name, ROOT / "tools" / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class SourcePreparationTests(unittest.TestCase):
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


if __name__ == "__main__":
    unittest.main()
