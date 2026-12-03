"""Real cost planner, safety policy and production pre-staging mesh gate."""
from pathlib import Path
import os,subprocess,tempfile,unittest
import test_profile_tab as compiled_harness
from test_hud_compass import function
ROOT=Path(__file__).resolve().parents[1]
class AdaptiveDetailTests(unittest.TestCase):
 def test_heaviest_resource_first_controller_recovery_and_asset_quarantine(self):
  with tempfile.TemporaryDirectory(prefix='twilight-adaptive-') as folder:
   binary=Path(folder)/'checks'
   built=subprocess.run([str(ROOT/'.tools/rust/bin/rustc'),'--edition=2024','--test',str(ROOT/'tests/adaptive_detail_harness.rs'),'-o',str(binary)],capture_output=True,text=True)
   self.assertEqual(built.returncode,0,built.stderr)
   ran=subprocess.run([str(binary)],capture_output=True,text=True);self.assertEqual(ran.returncode,0,ran.stdout+ran.stderr)
 def test_production_mesh_gate_blocks_invalid_assets_before_staging(self):
  path=ROOT/'upstream/crates/aurora-viewer/src/scene/jobs.rs'
  code='macro_rules! include_geometry { () => { '+function(path.read_text(),'pub fn geometry(')+' }; }'
  with tempfile.TemporaryDirectory(prefix='twilight-geometry-') as folder:
   p=Path(folder)/'guard.rs';p.write_text(code);old=os.environ.get('TWILIGHT_GEOMETRY_GUARD');os.environ['TWILIGHT_GEOMETRY_GUARD']=str(p)
   try:compiled_harness.ProfileTabTests().run_harness('asset_geometry_harness.rs',['aurora_render','glam','uuid'])
   finally:
    if old is None:os.environ.pop('TWILIGHT_GEOMETRY_GUARD',None)
    else:os.environ['TWILIGHT_GEOMETRY_GUARD']=old
