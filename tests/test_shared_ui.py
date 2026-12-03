from pathlib import Path
import os,tempfile,unittest
import test_profile_tab as harness
from test_hud_compass import function
ROOT=Path(__file__).resolve().parents[1]
class SharedUiTests(unittest.TestCase):
    def run_sources(self,name,contents):
        with tempfile.TemporaryDirectory(prefix='twilight-shared-ui-') as folder:
            old={key:os.environ.get(key)for key in contents}
            try:
                for key,text in contents.items():
                    path=Path(folder)/key;path.write_text(text);os.environ[key]=str(path)
                harness.ProfileTabTests().run_harness(name)
            finally:
                for key,value in old.items():
                    if value is None:os.environ.pop(key,None)
                    else:os.environ[key]=value
    def test_real_transparency_migration_toggle_and_enter_focus_handoff(self):
        settings=(ROOT/'upstream/crates/aurora-viewer/src/settings.rs').read_text()
        migration='macro_rules! include_migration {()=>{'+function(settings,'pub(crate) fn migrate_shared_transparency(')+'};}'
        app=(ROOT/'upstream/crates/aurora-viewer/src/app.rs').read_text()
        self.run_sources('shared_ui_harness.rs',{'TWILIGHT_OPACITY_MIGRATION':migration,'TWILIGHT_WANTED_GLASS':function(app,'fn wanted_disable_glass(')})
    def test_native_firestorm_quick_rows_and_tag_adjustment(self):
        source=(ROOT/'upstream/crates/aurora-viewer/src/ui/quick_prefs.rs').read_text()
        code='#[derive(Clone,Copy,PartialEq,Eq,Debug)]\n'+function(source,'pub enum Slot {')+'\n'+function(source,'impl Slot {')+'\n#[derive(Clone,Copy,PartialEq,Eq,Debug)]\n'+function(source,'pub enum NameTags {')+'\n'+function(source,'impl NameTags {')
        self.run_sources('quick_slots_harness.rs',{'TWILIGHT_QUICK_SLOTS':code})
