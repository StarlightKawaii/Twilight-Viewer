from pathlib import Path
import unittest
from compiled_libraries import preview_libraries
import test_appearance_presence as appearance
from test_hud_compass import function
ROOT=Path(__file__).resolve().parents[1]

class FirstPersonPositionTests(unittest.TestCase):
    def test_native_eye_position_offsets_defaults_locks_reset_and_saved_choices(self):
        settings=(ROOT/'upstream/crates/aurora-viewer/src/camera/settings.rs').read_text()
        types='\n'.join([
            '#[derive(Debug,Clone,Copy,PartialEq,Eq,Default,Serialize,Deserialize)]\n'+function(settings,'pub enum CameraPreset {'),
            'impl CameraPreset{'+function(settings,'pub fn values(')+'}',
            '#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]\n'+function(settings,'pub enum CameraFollowJoint {'),
            '#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]\n#[serde(default)]\n'+function(settings,'pub struct VrSettings {'),
            function(settings,'impl Default for VrSettings {'),
            '#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]\n#[serde(default)]\n'+function(settings,'pub struct CameraSettings {'),
            function(settings,'impl Default for CameraSettings {')])
        camera=(ROOT/'upstream/crates/aurora-viewer/src/camera/mod.rs').read_text()
        methods='impl Camera{'+function(camera,'fn twilight_first_person_eye(')+function(camera,'fn mouselook_eye(')+'}'
        reset='impl CameraSettings{'+function(settings,'pub(crate) fn twilight_reset_first_person_position(')+'}'
        appearance.AppearancePresenceTests().run_sources('first_person_position_harness.rs',{'TWILIGHT_CAMERA_TYPES':types,'TWILIGHT_POSITION_HOOK':methods,'TWILIGHT_POSITION_RESET':reset},['glam','serde','serde_json'],preview_libraries())
    def test_head_hiding_is_local_preserves_body_huds_other_avatars_and_secondary_views(self):
        scene=(ROOT/'upstream/crates/aurora-viewer/src/scene/mod.rs').read_text()
        methods='impl Scene{'+function(scene,'fn attachment_first_person_hidden(')+function(scene,'fn first_person_object_visible(')+'}'
        appearance.AppearancePresenceTests().run_sources('first_person_visibility_harness.rs',{'TWILIGHT_HEAD_VISIBILITY':methods},['aurora_render','glam'],preview_libraries())
