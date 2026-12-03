"""Run the viewer's actual alpha functions and validate its full scene shader."""
from pathlib import Path
import os,tempfile,unittest
import test_profile_tab as compiled_harness
from test_hud_compass import function
ROOT=Path(__file__).resolve().parents[1]
class AlphaModeTests(unittest.TestCase):
    def test_material_modes_hud_alpha_decode_unified_sort_and_full_shader(self):
        b=ROOT/'upstream/crates';scene=(b/'aurora-viewer/src/scene/mod.rs').read_text();jobs=(b/'aurora-viewer/src/scene/jobs.rs').read_text();blend=(b/'aurora-viewer/src/scene/blend_order.rs').read_text();shaders=b/'aurora-render/src/shaders'
        contents={
            'TWILIGHT_ALPHA_METHODS':'impl FaceDraw { '+'\n'.join(function(scene,s) for s in ['pub fn fully_transparent(','fn glares_when_blended('])+' fn water_exclusion(&self)->bool{false} }',
            'TWILIGHT_ALPHA_FUNCTIONS':'\n'.join([function(scene,'fn classify('),function(scene,'fn face_mode('),function(jobs,'pub fn classify_alpha('),function(jobs,'pub fn to_rgba(')]),
            'TWILIGHT_RIG_CMP':'impl RigOrder { '+function(blend,'fn draw_cmp(')+' }',
            'TWILIGHT_BLEND_SORT':function(blend,'fn rig_cmp(')+'\n'+function(blend,'pub fn sort('),
            'TWILIGHT_SCENE_SHADER':'\n'.join((shaders/name).read_text() for name in ['common.wgsl','water_spectrum.wgsl','object.wgsl','env.wgsl']),
        }
        with tempfile.TemporaryDirectory(prefix='twilight-alpha-') as folder:
            old={k:os.environ.get(k) for k in contents}
            try:
                for key,text in contents.items():
                    p=Path(folder)/key;p.write_text(text);os.environ[key]=str(p)
                compiled_harness.ProfileTabTests().run_harness('alpha_modes_harness.rs',['naga'])
            finally:
                for key,value in old.items():
                    if value is None:os.environ.pop(key,None)
                    else:os.environ[key]=value
