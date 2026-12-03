from pathlib import Path
import os,tempfile,unittest
from compiled_libraries import preview_libraries,message_libraries
import test_profile_tab as harness
from test_hud_compass import function
ROOT=Path(__file__).resolve().parents[1]
class WorkspaceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):cls.matched=preview_libraries();cls.wire=message_libraries()
    def test_real_preview_geometry_and_texture_memory_limits(self):
        source=(ROOT/'overlay/asset_preview.rs').read_text()
        with tempfile.TemporaryDirectory(prefix='twilight-preview-') as folder:
            path=Path(folder)/'preview.rs';path.write_text('\n'.join(function(source,k)for k in ['pub(crate) fn limited_image(', 'pub(crate) fn fit_parts(']))
            old=os.environ.get('TWILIGHT_PREVIEW_FUNCTIONS');os.environ['TWILIGHT_PREVIEW_FUNCTIONS']=str(path)
            try:
                harness.ProfileTabTests().run_harness('workspace_preview_harness.rs',['aurora_render','glam'],self.matched)
            finally:
                if old is None:os.environ.pop('TWILIGHT_PREVIEW_FUNCTIONS',None)
                else:os.environ['TWILIGHT_PREVIEW_FUNCTIONS']=old
    def test_head_anchor_and_exact_surface_rez_contract(self):
        source=(ROOT/'upstream/crates/aurora-net/src/inventory/rez.rs').read_text()
        source='\n'.join(line for line in source.splitlines() if not line.startswith('//!'))
        checksums=(ROOT/'upstream/crates/aurora-net/src/inventory/operations.rs').read_text()
        methods='\n'.join(function(checksums,k)for k in ['pub fn checksum(', 'pub(crate) fn checksum_in_folder('])
        head=function((ROOT/'upstream/crates/aurora-viewer/src/scene/mod.rs').read_text(),'pub fn name_tag_anchor(')
        with tempfile.TemporaryDirectory(prefix='twilight-rez-head-') as folder:
            item='#[derive(Debug,Clone,Default)]\n'+function((ROOT/'upstream/crates/aurora-net/src/inventory.rs').read_text(),'pub struct InvItem {')
            group='macro_rules! destination_group {()=>{'+function((ROOT/'upstream/crates/aurora-viewer/src/world/groups.rs').read_text(),'pub fn group_for_rez_at(')+'};}'
            props_type='#[derive(Default)]\n'+function((ROOT/'upstream/crates/aurora-net/src/build.rs').read_text(),'pub struct ObjectProps {')
            parser=(ROOT/'upstream/crates/aurora-net/src/session/build_cmds.rs').read_text()
            props_parser='\n'.join(function(parser,k)for k in ['pub(super) fn parse_properties(', 'pub(super) fn parse_family('])
            contents={'TWILIGHT_OBJECT_PROPS_TYPE':props_type,'TWILIGHT_OBJECT_PROPS_PARSER':props_parser,'TWILIGHT_REZ_GROUP_FUNCTION':group,'TWILIGHT_REZ_ITEM':item,'TWILIGHT_REZ_SOURCE':source,'TWILIGHT_REZ_CHECKSUM':methods,'TWILIGHT_HEAD_ANCHOR':'macro_rules! head_anchor {()=>{'+head+'};}'}
            old={k:os.environ.get(k)for k in contents}
            try:
                for key,text in contents.items():
                    p=Path(folder)/key;p.write_text(text);os.environ[key]=str(p)
                harness.ProfileTabTests().run_harness('rez_head_harness.rs',['aurora_msg','uuid','glam'],self.wire)
            finally:
                for key,value in old.items():
                    if value is None:os.environ.pop(key,None)
                    else:os.environ[key]=value
    def test_unblock_still_enforces_hard_gpu_validation(self):
        harness.ProfileTabTests().run_harness('blocked_controls_harness.rs',['uuid'])
    def test_saved_toolbar_migration_preserves_custom_commands_and_later_choices(self):
        source=(ROOT/'upstream/crates/aurora-viewer/src/ui/toolbar.rs').read_text()
        body='macro_rules! migrate_toolbar {()=>{'+function(source,'pub fn migrate_twilight_toolbar(')+'};}'
        with tempfile.TemporaryDirectory(prefix='twilight-toolbar-') as folder:
            p=Path(folder)/'migration.rs';p.write_text(body);old=os.environ.get('TWILIGHT_TOOLBAR_MIGRATION');os.environ['TWILIGHT_TOOLBAR_MIGRATION']=str(p)
            try:harness.ProfileTabTests().run_harness('toolbar_settings_harness.rs',['uuid'])
            finally:
                if old is None:os.environ.pop('TWILIGHT_TOOLBAR_MIGRATION',None)
                else:os.environ['TWILIGHT_TOOLBAR_MIGRATION']=old
    def test_preview_jobs_recover_downloads_respect_quarantine_and_cache_refusals(self):
        source=(ROOT/'overlay/asset_preview.rs').read_text().replace('//!','//')
        with tempfile.TemporaryDirectory(prefix='twilight-preview-driver-') as folder:
            p=Path(folder)/'driver.rs';p.write_text(source);old=os.environ.get('TWILIGHT_PREVIEW_DRIVER');os.environ['TWILIGHT_PREVIEW_DRIVER']=str(p)
            try:harness.ProfileTabTests().run_harness('preview_driver_harness.rs',['aurora_render','glam','uuid','egui'],self.matched)
            finally:
                if old is None:os.environ.pop('TWILIGHT_PREVIEW_DRIVER',None)
                else:os.environ['TWILIGHT_PREVIEW_DRIVER']=old
