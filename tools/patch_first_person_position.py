"""Bounded local desktop first-person camera position controls."""
import json

def apply(root,read,write,edit):
    b='crates/aurora-viewer/src/'
    write(b+'camera/twilight_first_person_position.rs',(root/'overlay/first_person_position.rs').read_text())
    p=b+'camera/mod.rs'
    edit(p,'mod mouselook_zoom;','mod mouselook_zoom;\nmod twilight_first_person_position;')
    edit(p,'CameraMode::Mouselook => self.mouselook_eye(agent, s, f.eye_offset),','CameraMode::Mouselook => self.twilight_first_person_eye(agent, s, f.eye_offset),')
    edit(p,'    fn mouselook_eye(&self, agent: &AgentState, s: &CameraSettings, eye_offset: Option<Vec3>) -> Vec3 {','''    /// Twilight extension to the legacy eye position. Keep the native posed
    /// eyes and mouse aim; adjust only the desktop first-person camera target.
    fn twilight_first_person_eye(&self,agent:&AgentState,s:&CameraSettings,eye_offset:Option<Vec3>)->Vec3 {
        let eye=self.mouselook_eye(agent,s,eye_offset);
        twilight_first_person_position::adjust(eye,self.frame_rotation(agent)*Vec3::X,
            s.twilight_first_person_forward_cm,s.twilight_first_person_height_cm,
            self.vr_mode.is_none() && self.fixed_view.is_none() && !self.rlva.preset_locked)
    }
    fn mouselook_eye(&self, agent: &AgentState, s: &CameraSettings, eye_offset: Option<Vec3>) -> Vec3 {''')
    p=b+'camera/settings.rs'
    edit(p,'    pub mouselook_follow_eyes: bool,','''    pub mouselook_follow_eyes: bool,
    /// Desktop first-person position adjustments in centimetres; zero is native.
    pub twilight_first_person_forward_cm: f32,
    pub twilight_first_person_height_cm: f32,''')
    edit(p,'            twilight_body_default_applied: true,\n            mouselook_follow_eyes: true,','''            twilight_body_default_applied: true,
            mouselook_follow_eyes: true,
            twilight_first_person_forward_cm: 0.0,
            twilight_first_person_height_cm: 0.0,''')
    edit(p,'        self.mouselook_zoom_fov = super::mouselook_zoom::sanitize(self.mouselook_zoom_fov);','''        self.mouselook_zoom_fov = super::mouselook_zoom::sanitize(self.mouselook_zoom_fov);
        self.twilight_first_person_forward_cm=super::twilight_first_person_position::sanitize_cm(self.twilight_first_person_forward_cm);
        self.twilight_first_person_height_cm=super::twilight_first_person_position::sanitize_cm(self.twilight_first_person_height_cm);''')
    # Insert in the production settings impl, rather than the test literals.
    edit(p,'    /// Settings coming from an edited or older file: finite and in range.\n    pub fn sanitized(mut self) -> CameraSettings {','''    /// Reset only the desktop first-person position; preserve other choices.
    pub(crate) fn twilight_reset_first_person_position(&mut self)->bool {
        let changed=self.twilight_first_person_forward_cm!=0.0 || self.twilight_first_person_height_cm!=0.0;
        self.twilight_first_person_forward_cm=0.0;self.twilight_first_person_height_cm=0.0;
        changed
    }
    /// Settings coming from an edited or older file: finite and in range.
    pub fn sanitized(mut self) -> CameraSettings {''')
    p=b+'ui/options/pages/camera.rs'
    edit(p,'''        cx.toggle(
            tr!("ui-options-camera-follow-eyes"),''','''        cx.note(tr!("twilight-first-person-position-help"));
        cx.subs(cx.st.rlva_camera_preset_locked,|cx| {
            cx.slider(tr!("twilight-first-person-forward"),tr!("twilight-first-person-forward-help"),
                &field!(camera.twilight_first_person_forward_cm),-30.0..=30.0," cm");
            cx.slider(tr!("twilight-first-person-height"),tr!("twilight-first-person-height-help"),
                &field!(camera.twilight_first_person_height_cm),-30.0..=30.0," cm");
            cx.row(tr!("twilight-first-person-position"),tr!("twilight-first-person-reset-help"),
                &fields!(camera.twilight_first_person_forward_cm,camera.twilight_first_person_height_cm),|ui,s| {
                    ui.button(tr!("twilight-first-person-reset")).clicked() && s.camera.twilight_reset_first_person_position()
                });
        });
        cx.toggle(
            tr!("ui-options-camera-follow-eyes"),''')
    for lang,values in json.loads((root/'overlay/first_person_position_locales.json').read_text()).items():
        p=f'crates/aurora-i18n/locales/{lang}.ftl';write(p,read(p)+'\n# Twilight first-person camera position\n'+''.join(key+' = '+value+'\n'for key,value in values.items()))
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'\n\n### Twilight first-person camera position\nOptional desktop-only offsets, bounded to ±30 cm per axis, are applied to the native posed eye before existing draw-distance and ground constraints. Horizontal movement follows the camera heading without pitch changing its height; vertical movement uses world up. Zero preserves native eye placement. Runtime and load sanitizers reject non-finite values. VR, fixed views and RLVa preset locks bypass these offsets. The native head/attachment visibility remains a local primary-view draw mask, retaining body, HUD, third-person, other-avatar and secondary-view rendering. No avatar transforms, animations or inventory items are changed. The private Appearance T-pose preview remains independent. This deliberately extends the Legacy Viewer eye-position behavior for avatar fit.\n')
    write('TASKS.md',read('TASKS.md')+'\n\n## Twilight first-person camera fit\n- [x] Add forward/back and height sliders, bounded to ±30 cm, with a dedicated reset.\n- [x] Preserve native eye defaults, mouse aim, head visibility, body and HUD rendering.\n- [x] Keep VR, fixed views and RLVa camera locks authoritative.\n- [ ] Human verify first-person fit with the worn avatar and seated poses.\n')
