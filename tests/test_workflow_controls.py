"""Exercise the actual UI controls and native row-click handler without a grid or GPU."""
from pathlib import Path
import tempfile,os,unittest
from test_hud_compass import function
import test_profile_tab as harness
ROOT=Path(__file__).resolve().parents[1]
class WorkflowTests(unittest.TestCase):
    def test_separated_menu_headings_and_safe_independent_photo_switches(self):
        harness.ProfileTabTests().run_harness('workflow_controls_harness.rs')
    def test_person_single_click_and_modified_selection(self):
        source=(ROOT/'upstream/crates/aurora-viewer/src/ui/people/rows.rs').read_text()
        code='#[derive(Clone,Copy)]\n'+function(source,'struct SheetPress {')+'\n#[derive(Default)]\n'+function(source,'pub(super) struct RowAction {')+'\n'+function(source,'pub(super) fn select(')
        with tempfile.TemporaryDirectory(prefix='twilight-person-click-') as folder:
            path=Path(folder)/'rows.rs';path.write_text(code)
            old=os.environ.get('TWILIGHT_ROWS_SELECT');os.environ['TWILIGHT_ROWS_SELECT']=str(path)
            try:harness.ProfileTabTests().run_harness('person_click_harness.rs')
            finally:
                if old is None:os.environ.pop('TWILIGHT_ROWS_SELECT',None)
                else:os.environ['TWILIGHT_ROWS_SELECT']=old
    def test_texture_zoom_uses_actual_preview_and_preserves_original_size(self):
        source=(ROOT/'overlay/asset_pane.rs').read_text()
        with tempfile.TemporaryDirectory(prefix='twilight-texture-zoom-') as folder:
            path=Path(folder)/'texture.rs';path.write_text(function(source,'fn texture_view('))
            old=os.environ.get('TWILIGHT_TEXTURE_VIEW');os.environ['TWILIGHT_TEXTURE_VIEW']=str(path)
            try:harness.ProfileTabTests().run_harness('texture_zoom_harness.rs')
            finally:
                if old is None:os.environ.pop('TWILIGHT_TEXTURE_VIEW',None)
                else:os.environ['TWILIGHT_TEXTURE_VIEW']=old
    def test_photo_boost_restores_settings_after_hardware_limits_and_manual_edits(self):
        import re
        source=(ROOT/'upstream/crates/aurora-viewer/src/snapshot/quality.rs').read_text()
        preset=(ROOT/'upstream/crates/aurora-viewer/src/graphics_presets.rs').read_text()
        fields=re.findall(r'pub (\w+): (\w+),',function(preset,'pub struct Values {'))
        values='#[derive(Debug,Clone,Copy,PartialEq,Default)]\nstruct Values {'+','.join(name+':'+('u8'if typ=='Effects'else typ)for name,typ in fields)+'}\n'
        code='#[derive(Debug,Clone,PartialEq)]\n'+function(source,'pub struct Held {')+'\n'+'\n'.join(function(source,marker)for marker in ['macro_rules! adopt {','macro_rules! steer {','macro_rules! each_value {','impl Held {','pub fn boost('])
        with tempfile.TemporaryDirectory(prefix='twilight-photo-restore-') as folder:
            old={key:os.environ.get(key)for key in ['TWILIGHT_PHOTO_VALUES','TWILIGHT_PHOTO_HELD']}
            try:
                for key,text in [('TWILIGHT_PHOTO_VALUES',values),('TWILIGHT_PHOTO_HELD',code)]:
                    path=Path(folder)/key;path.write_text(text);os.environ[key]=str(path)
                harness.ProfileTabTests().run_harness('photo_restore_harness.rs',[])
            finally:
                for key,value in old.items():
                    if value is None:os.environ.pop(key,None)
                    else:os.environ[key]=value
