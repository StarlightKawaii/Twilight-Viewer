//! Twilight's local exploration/building controls. Uses the existing camera,
//! building permissions and simulator movement, without a new wire protocol.

use super::*;

#[path = "twilight_state.rs"]
mod state;
pub(super) use state::TwilightInput;

impl App {
    /// Runs after the current session's events, before pointer capture.
    pub(super) fn twilight_frame(&mut self) {
        if self.settings.twilight_mmo_interface {
            self.chat_ui.twilight_mmo = true;
            if !self.twilight_input.layout_placed && self.in_world() {
                self.twilight_input.layout_placed = true;
                self.settings.camera.mouselook_follow_eyes = true;
                self.settings.camera.show_interface_in_mouselook = true;
                if !self.rlva_refuses_shortcut(Action::Minimap) { self.panels.minimap = true; }
                let work = ui::layout::work_area(&self.egui_ctx);
                let map = ui::minimap::default_rect(work);
                ui::widgets::place_floater(&self.egui_ctx, "minimap", map.min, map.size());
                ui::widgets::place_floater(&self.egui_ctx, "conversations",
                    egui::pos2(work.left() + 8.0, (work.bottom() - 320.0).max(work.top())),
                    egui::vec2(560.0, 310.0));
            }
            if self.context_menu.is_none() && !self.clicks.waiting() {
                self.twilight_input.pointer_menu = false;
            }
        } else {
            self.chat_ui.twilight_mmo = false;
        }
        // Building opened from an object's menu gets the same free pointer
        // and ordinary editing camera as the B shortcut.
        if self.settings.twilight_first_person && self.build.open && self.camera.mouselook()
            && !self.rlva_refuses_shortcut(Action::Mouselook) {
            self.toggle_mouselook();
            self.twilight_stop_held_movement();
            self.set_mouselook_grab(false);
            self.twilight_input.return_from_build = true;
        }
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
                Ok("chat") => self.start_chat(),
                Ok("chat-hidden") => {},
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
            eprintln!("twilight-mmo-bubbles shown={} opacity={}", self.chat_bubbles(), self.settings.chat_bubble_opacity);
            eprintln!("twilight-mmo chat={} requested={} eyes={} map={}",
                self.panels.chat, self.twilight_input.chat_requested,
                self.settings.camera.mouselook_follow_eyes, self.panels.minimap);
            eprintln!(
                "twilight-smoke build={} photo={} mouselook={}",
                self.build.open, self.panels.snapshot, self.camera.mouselook()
            );
            if std::env::var("TWILIGHT_DEMO_CONTROLS").as_deref() == Ok("bulk") {
                eprintln!("twilight-bulk-ui open={}", self.twilight_scripts_demo_open());
            }
        }
    }

    pub(super) fn twilight_pointer_free(&self) -> bool {
        self.settings.twilight_mmo_interface && (
            self.twilight_input.pointer_unlocked || self.build.open || self.panels.chat || self.panels.inventory || self.panels.world_map
            || self.twilight_input.pointer_menu || self.context_menu.is_some())
    }

    pub(super) fn twilight_escape_pointer(&mut self) -> bool {
        if !self.settings.twilight_mmo_interface || !self.in_world() || !self.camera.mouselook()
            || self.context_menu.is_some() || self.build.open
            || egui::Popup::is_any_open(&self.egui_ctx) { return false; }
        if self.panels.world_map { self.panels.world_map = false; return true; }
        if self.panels.inventory { self.panels.inventory = false; return true; }
        self.twilight_input.pointer_unlocked = !self.twilight_input.pointer_unlocked;
        self.twilight_stop_held_movement();
        self.set_mouselook_grab(!self.twilight_input.pointer_unlocked);
        true
    }

    pub(super) fn twilight_start_chat(&mut self) {
        self.twilight_input.chat_requested = true;
        self.twilight_stop_held_movement();
        self.set_mouselook_grab(false);
        self.chat_ui.contacts = false;
        self.chat_ui.show_profile = false;
        self.chat_ui.conv_focus_request = true;
        ui::notifications::open_conversations(&self.egui_ctx, &mut self.panels.chat);
        ui::widgets::bring_floater_front(&self.egui_ctx, "conversations");
    }

    pub(super) fn twilight_close_chat(&mut self) -> bool {
        if !self.settings.twilight_mmo_interface || !self.panels.chat { return false; }
        self.panels.chat = false;
        self.twilight_input.chat_requested = false;
        self.chat_ui.let_keyboard_go();
        true
    }

    pub(super) fn twilight_panel_pointer(&mut self) {
        if self.settings.twilight_mmo_interface {
            self.twilight_stop_held_movement();
            self.set_mouselook_grab(false);
        }
    }

    pub(super) fn twilight_stop_held_movement(&mut self) {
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
            self.twilight_input.pointer_unlocked = false;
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

