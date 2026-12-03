"""Exercise live-parent HUD labels and real compass/nearby drawing without a grid."""
from pathlib import Path
import os
import tempfile
import unittest
import test_profile_tab as compiled_harness
ROOT=Path(__file__).resolve().parents[1]

def function(text,signature):
    start=text.index(signature);brace=text.index('{',start);depth=1;end=brace+1
    while depth:
        if text[end]=='{':depth+=1
        if text[end]=='}':depth-=1
        end+=1
    return text[start:end]

class HudCompassTests(unittest.TestCase):
    def test_hud_text_uses_live_parents_and_preserves_alpha_and_restrictions(self):
        b=ROOT/'upstream/crates/aurora-viewer/src'
        with tempfile.TemporaryDirectory(prefix='twilight-hud-') as folder:
            files={
                'TWILIGHT_HUD_DRAW':function((b/'ui/hud.rs').read_text(),'pub fn draw_attachments('),
                'TWILIGHT_HUD_DEPTH':function((b/'scene/hud.rs').read_text(),'fn hud_text_depth('),
                'TWILIGHT_HUD_ROOT_MACRO':'macro_rules! include_hud_root { () => { '+function((b/'world/hud_scale.rs').read_text(),'pub fn hud_root(')+' }; }',
            }
            old={k:os.environ.get(k) for k in files}
            try:
                for key,text in files.items():
                    p=Path(folder)/key;p.write_text(text);os.environ[key]=str(p)
                compiled_harness.ProfileTabTests().run_harness('hud_text_harness.rs',['egui','glam'])
            finally:
                for key,value in old.items():
                    if value is None:os.environ.pop(key,None)
                    else:os.environ[key]=value
    def test_compass_clip_rotation_outline_range_and_restricted_rows(self):
        compiled_harness.ProfileTabTests().run_harness('compass_nearby_harness.rs',['egui','aurora_i18n'])
