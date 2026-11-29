//! Twilight's local exploration/building controls. Uses the existing camera,
//! building permissions and simulator movement, without a new wire protocol.

use super::*;

#[path = "twilight_state.rs"]
mod state;
pub(super) use state::TwilightInput;

impl App {
    /// Runs after the current session's events, before pointer capture.
    pub(super) fn twilight_frame(&mut self) {
        let enabled = self.settings.twilight_first_person
            && (!self.demo || std::env::var_os("TWILIGHT_DEMO_CONTROLS").is_some());
        let ready = enabled
            && self.focused
            && self.vr_mode.is_none()
            && !self.build.open
            && !self.panels.snapshot
            && !self.panels.settings
            && !self.exit_prompt.open
            && !self.avatar_studio.active
            && !self.studio_transition.busy()
            && !self.egui_ctx.egui_wants_keyboard_input()
            && !egui::Popup::is_any_open(&self.egui_ctx)
            && self.media.focus.is_none()
            && !self.web_has_focus();
        let world = self.in_world();
        if self.demo && world && self.frame_count == 350 && std::env::var_os("TWILIGHT_MIST_CHECK").is_some() {
            let mist_faces = self.scene.gpu.iter().flat_map(|g| &g.faces).filter(|f| f.rez_mist).count();
            eprintln!("twilight-mist enabled={} faces={mist_faces}", self.scene.rez.enabled);
        }
        if self.twilight_input.arrival(world, ready)
            && !self.camera.mouselook()
            && !self.rlva_refuses_shortcut(Action::Mouselook)
        {
            self.toggle_mouselook();
        }
        // Deliberate offline actions for the Mac smoke captures. Never run
        // on a grid and never read or change the human's saved preferences.
        if self.demo && world && self.frame_count >= 720 && !self.twilight_input.demo_action_done {
            self.twilight_input.demo_action_done = true;
            match std::env::var("TWILIGHT_DEMO_CONTROLS").as_deref() {
                Ok("build") => self.twilight_toggle_build(),
                Ok("photo") => self.twilight_photo(),
                Ok("bulk") => {
                    if self.camera.mouselook() { self.toggle_mouselook(); }
                    self.twilight_scripts_demo();
                }
                Ok("asset") => {
                    if self.camera.mouselook() { self.toggle_mouselook(); }
                    self.inventory_ui.twilight_asset_workspace = true;
                }
                _ => {}
            }
            eprintln!(
                "twilight-smoke build={} photo={} mouselook={}",
                self.build.open, self.panels.snapshot, self.camera.mouselook()
            );
            if std::env::var("TWILIGHT_DEMO_CONTROLS").as_deref() == Ok("bulk") {
                eprintln!("twilight-bulk-ui open={}", self.twilight_scripts_demo_open());
            }
        }
    }

    fn twilight_stop_held_movement(&mut self) {
        self.down.clear();
        self.input = MoveInput::default();
        self.check_temp_run();
    }

    /// B, also rebindable in Preferences > Controls > Shortcuts. Equivalent
    /// to the existing Edit tool, with the pointer explicitly released.
    /// Follows LLToolMgr::buildEnabledOrActive and enterBuildMode
    /// (indra/newview/lltoolmgr.cpp); never weakens ownership or parcel checks.
    pub(super) fn twilight_toggle_build(&mut self) {
        if self.build.open {
            self.build.close(&mut self.world, &mut self.settings.build);
            self.flush_build();
            let resume = std::mem::take(&mut self.twilight_input.return_from_build);
            if resume && !self.camera.mouselook() && !self.rlva_refuses_shortcut(Action::Mouselook) {
                self.toggle_mouselook();
            }
            return;
        }
        if !self.world.rlva_can_build() {
            return;
        }
        let resume = self.camera.mouselook();
        if resume {
            if self.rlva_refuses_shortcut(Action::Mouselook) {
                return;
            }
            self.toggle_mouselook();
        }
        self.twilight_stop_held_movement();
        self.set_mouselook_grab(false);
        self.build.open_build(crate::build::Tool::Edit);
        self.flush_build();
        self.twilight_input.return_from_build = resume;
    }

    /// P and the original photo shortcut share the photo workspace. Opening
    /// it from first person first gives the pointer back. The existing photo
    /// code keeps its camera, lighting restoration and capture permissions.
    pub(super) fn twilight_photo(&mut self) {
        if !self.panels.snapshot {
            if self.camera.mouselook() {
                if self.rlva_refuses_shortcut(Action::Mouselook) {
                    return;
                }
                self.toggle_mouselook();
            }
            self.twilight_stop_held_movement();
            self.set_mouselook_grab(false);
        }
        self.photo_window_shortcut();
    }
}

