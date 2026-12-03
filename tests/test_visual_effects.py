"""Check the real default-off effects policy without opening a viewer."""
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


class VisualEffectsTests(unittest.TestCase):
    def test_effect_gating_preserves_choices_and_standard_quality(self):
        rustc = ROOT / ".tools/rust/bin/rustc"
        if not rustc.exists():
            found = shutil.which("rustc")
            if not found:
                self.skipTest("Rust compiler unavailable")
            rustc = Path(found)
        with tempfile.TemporaryDirectory(prefix="twilight-visual-effects-") as folder:
            binary = Path(folder) / "visual-effects-tests"
            built = subprocess.run([str(rustc), "--edition=2024", "--test", str(ROOT / "tests/visual_effects_harness.rs"), "-o", str(binary)], capture_output=True, text=True)
            self.assertEqual(built.returncode, 0, built.stderr[-6000:])
            ran = subprocess.run([str(binary)], capture_output=True, text=True)
            self.assertEqual(ran.returncode, 0, ran.stdout + ran.stderr)
