"""Exercise camera/control policy and real egui surface painting."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
import test_profile_tab as compiled_harness

ROOT=Path(__file__).resolve().parents[1]


class CameraSurfaceTests(unittest.TestCase):
    def test_camera_routing_eye_filter_and_texture_backoff(self):
        with tempfile.TemporaryDirectory(prefix="twilight-camera-") as folder:
            binary=Path(folder)/"camera-tests"
            result=subprocess.run([str(ROOT/'.tools/rust/bin/rustc'),'--edition=2024','--test',str(ROOT/'tests/camera_controls_harness.rs'),'-o',str(binary)],capture_output=True,text=True)
            self.assertEqual(result.returncode,0,result.stderr)
            ran=subprocess.run([str(binary)],capture_output=True,text=True)
            self.assertEqual(ran.returncode,0,ran.stdout+ran.stderr)

    def test_marble_keeps_alpha_and_control_geometry(self):
        old=os.environ.get('CARGO_MANIFEST_DIR')
        os.environ['CARGO_MANIFEST_DIR']=str(ROOT/'upstream/crates/aurora-viewer')
        try:
            compiled_harness.ProfileTabTests().run_harness('surface_harness.rs',['egui','image'])
        finally:
            if old is None:os.environ.pop('CARGO_MANIFEST_DIR',None)
            else:os.environ['CARGO_MANIFEST_DIR']=old
