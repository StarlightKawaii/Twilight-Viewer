"""Exercise the real first-person right-click handler without grid input."""
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


class FirstPersonMenuTests(unittest.TestCase):
    def test_press_release_pointer_and_ui_ownership(self):
        rustc = ROOT / ".tools/rust/bin/rustc"
        if not rustc.exists():
            found = shutil.which("rustc")
            if not found:
                self.skipTest("Rust compiler unavailable")
            rustc = Path(found)
        with tempfile.TemporaryDirectory(prefix="twilight-first-person-menu-") as folder:
            binary = Path(folder) / "first-person-menu-tests"
            built = subprocess.run([str(rustc), "--edition=2024", "--test", str(ROOT / "tests/first_person_menu_harness.rs"), "-o", str(binary)], capture_output=True, text=True)
            self.assertEqual(built.returncode, 0, built.stderr[-6000:])
            ran = subprocess.run([str(binary)], capture_output=True, text=True)
            self.assertEqual(ran.returncode, 0, ran.stdout + ran.stderr)
