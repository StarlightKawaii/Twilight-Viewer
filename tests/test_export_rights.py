"""Run the actual export gate against controlled identity and inventory facts."""
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]


class ExportRightsTests(unittest.TestCase):
    def test_creator_checks_include_megaprims_meshes_and_sculpt_maps(self):
        rustc = ROOT / ".tools/rust/bin/rustc"
        if not rustc.exists():
            found = shutil.which("rustc")
            if not found:
                self.skipTest("Rust compiler unavailable")
            rustc = Path(found)
        with tempfile.TemporaryDirectory(prefix="twilight-export-") as folder:
            binary = Path(folder) / "export-rights-tests"
            built = subprocess.run([str(rustc), "--edition=2024", "--test", str(ROOT / "tests/export_rights_harness.rs"), "-o", str(binary)], capture_output=True, text=True)
            self.assertEqual(built.returncode, 0, built.stderr[-6000:])
            ran = subprocess.run([str(binary)], capture_output=True, text=True)
            self.assertEqual(ran.returncode, 0, ran.stdout + ran.stderr)
