"""Real hardware policy against the compiled renderer's settings types."""
import unittest
import test_profile_tab as compiled_harness
import os,tempfile
from pathlib import Path
from test_hud_compass import function
ROOT=Path(__file__).resolve().parents[1]
class GraphicsSafetyTests(unittest.TestCase):
 def test_device_limits_effective_rendering_and_emergency_lock(self):
  compiled_harness.ProfileTabTests().run_harness('graphics_safety_harness.rs',['aurora_render'])
 def test_recommendation_preserves_the_hardware_preset(self):
  source=(ROOT/'upstream/crates/aurora-viewer/src/graphics_presets.rs').read_text()
  implementation='impl Preset {\n'+'\n'.join(function(source,s)for s in ['pub fn for_machine(','fn lower(','pub fn apply_recommended('])+'\n}'
  # Include the former helper when checking an old source, so the regression
  # fails on its behavior rather than an unresolved symbol.
  if 'fn apply_twilight_reference('in source:implementation+='\n'+function(source,'fn apply_twilight_reference(')
  with tempfile.TemporaryDirectory(prefix='twilight-recommendation-')as folder:
   p=Path(folder)/'recommendation.rs';p.write_text(implementation)
   previous=os.environ.get('TWILIGHT_RECOMMENDED_IMPL');os.environ['TWILIGHT_RECOMMENDED_IMPL']=str(p)
   try:compiled_harness.ProfileTabTests().run_harness('recommended_graphics_harness.rs',[])
   finally:
    if previous is None:os.environ.pop('TWILIGHT_RECOMMENDED_IMPL',None)
    else:os.environ['TWILIGHT_RECOMMENDED_IMPL']=previous
