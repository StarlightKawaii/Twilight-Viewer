"""Compile the real attachment-menu bridge without the viewer's portal test dependencies."""
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


class AttachmentMenuTests(unittest.TestCase):
    def test_live_item_resolution_restrictions_and_stale_world_pick(self):
        rustc = ROOT / ".tools/rust/bin/rustc"
        if not rustc.exists():
            available = shutil.which("rustc")
            if not available:
                self.skipTest("Rust compiler unavailable")
            rustc = Path(available)
        with tempfile.TemporaryDirectory(prefix="twilight-menu-") as folder:
            binary = Path(folder) / "attachment-menu-tests"
            built = subprocess.run([str(rustc), "--edition=2024", "--test", str(ROOT / "tests/attachment_menu_harness.rs"), "-o", str(binary)], capture_output=True, text=True)
            self.assertEqual(built.returncode, 0, built.stderr)
            ran = subprocess.run([str(binary)], capture_output=True, text=True)
            self.assertEqual(ran.returncode, 0, ran.stdout + ran.stderr)
