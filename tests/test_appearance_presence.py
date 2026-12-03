from pathlib import Path
import os,re,tempfile,unittest
import test_profile_tab as harness
from test_hud_compass import function
from compiled_libraries import preview_libraries
ROOT=Path(__file__).resolve().parents[1]
class AppearancePresenceTests(unittest.TestCase):
    def run_sources(self,name,contents,names,libraries=None):
        with tempfile.TemporaryDirectory(prefix='twilight-appearance-presence-') as folder:
            old={key:os.environ.get(key)for key in contents}
            try:
                for key,text in contents.items():
                    path=Path(folder)/key;path.write_text(text);os.environ[key]=str(path)
                harness.ProfileTabTests().run_harness(name,names,libraries)
            finally:
                for key,value in old.items():
                    if value is None:os.environ.pop(key,None)
                    else:os.environ[key]=value
    def test_actual_avatar_jobs_retry_empty_data_and_keep_a_visible_model(self):
        source=(ROOT/'upstream/crates/aurora-viewer/src/twilight_dressing.rs').read_text().replace('//!','//')
        preview=(ROOT/'upstream/crates/aurora-viewer/src/shape_editor/preview.rs').read_text()
        pose='impl Snapshot {'+function(preview,'pub(crate) fn twilight_t_pose(')+'}'
        self.run_sources('appearance_loading_harness.rs',{'TWILIGHT_DRESSING_SOURCE':source,'TWILIGHT_PREVIEW_T_POSE':pose},['aurora_render','glam','uuid','egui'],preview_libraries())
    def test_real_camera_defaults_saved_choices_and_close_projection(self):
        settings=(ROOT/'upstream/crates/aurora-viewer/src/camera/settings.rs').read_text()
        types='\n'.join([
            '#[derive(Debug,Clone,Copy,PartialEq,Eq,Default,Serialize,Deserialize)]\n'+function(settings,'pub enum CameraPreset {'),
            'impl CameraPreset{'+function(settings,'pub fn values(')+'}',
            '#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]\n'+function(settings,'pub enum CameraFollowJoint {'),
            '#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]\n#[serde(default)]\n'+function(settings,'pub struct VrSettings {'),
            function(settings,'impl Default for VrSettings {'),
            '#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]\n#[serde(default)]\n'+function(settings,'pub struct CameraSettings {'),
            function(settings,'impl Default for CameraSettings {'),
        ])
        camera=(ROOT/'upstream/crates/aurora-viewer/src/camera/mod.rs').read_text()
        projections='impl ProjectionCamera {'+'\n'.join(function(camera,marker)for marker in ['pub fn proj(','pub fn photo_proj('])+'}'
        migration=function((ROOT/'overlay/appearance_presence.rs').read_text(),'pub(crate) fn first_person_body_default(')
        near=re.search(r'near: (0\.\d+),',camera).group(1)+'f32'
        self.run_sources('first_person_view_harness.rs',{'TWILIGHT_CAMERA_TYPES':types,'TWILIGHT_CAMERA_PROJECTION':projections,'TWILIGHT_BODY_MIGRATION':migration,'TWILIGHT_CAMERA_NEAR':near},['glam','serde','serde_json'],preview_libraries())
