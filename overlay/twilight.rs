//! Twilight's local exploration/building controls. Uses the existing camera,
//! building permissions and simulator movement, without a new wire protocol.

use super::*;

#[path = "twilight_state.rs"]
mod state;
pub(super) use state::TwilightInput;

impl App {
    /// Runs after the current session's events, before pointer capture.
    pub(super) fn twilight_frame(&mut self) {
        self.twilight_workspace_frame();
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
            // Closing with a window's X follows the same path as Escape.
            if !self.panels.chat && self.twilight_input.chat_requested {
                self.twilight_input.chat_requested = false;
                self.chat_ui.let_keyboard_go();
            }
            let ui_active = self.twilight_ui_active();
            if self.twilight_input.follow_ui(ui_active) && ui_active {
                self.twilight_stop_held_movement();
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
        if self.demo && self.frame_count == 740 {
            if let Some((yaw, pitch)) = self.twilight_input.demo_expected_view.take() {
                let stable = (self.world.agent.yaw - yaw).sin().abs() < 0.01
                    && (self.world.agent.pitch - pitch).abs() < 0.01;
                eprintln!("twilight-pointer-stable {stable}");
            }
        }
        if self.demo && world && self.frame_count == 715
            && std::env::var_os("TWILIGHT_CORNER_CHAT_CHECK").is_some() {
            self.world.apply(NetEvent::Chat(aurora_net::ChatMessage {
                from_name: "Twilight Offline Test".into(),
                source_id: self.world.agent_id,
                owner_id: self.world.agent_id,
                source_type: aurora_net::ChatSourceType::Agent,
                chat_type: aurora_net::ChatType::Normal,
                region: Some(crate::demo::HANDLE),
                position: self.world.agent.position,
                message: "Nearby chat stays here while the input is closed.".into(),
            }));
        }
        if self.demo && world && std::env::var_os("TWILIGHT_OFFLINE_TEST").is_some() {
            if std::env::var("TWILIGHT_DEMO_CONTROLS").as_deref()==Ok("workspace") {
                let tab=match self.frame_count {730=>Some(1),740=>Some(2),750=>Some(3),760=>Some(4),770=>Some(0),_=>None};
                if let Some(tab)=tab {self.twilight_select_screen(Some(tab));}
                if [725,735,745,755,765,810].contains(&self.frame_count) {
                    eprintln!("twilight-workspace tab={:?} inventory={} map={} people={} groups={} places={}",self.twilight_input.workspace,self.panels.inventory,self.panels.world_map,self.panels.people,self.panels.people_tab==ui::people::TAB_GROUPS,self.panels.places);
                    if self.twilight_input.workspace==Some(0) {eprintln!("twilight-appearance preview={} slots={}",crate::twilight_dressing::model(&self.egui_ctx).is_some(),self.world.avatar_lib.attach_points.len());}
                }
            }
            if self.frame_count==750 && std::env::var("TWILIGHT_DEMO_CONTROLS").as_deref()==Ok("main-menu") {
                eprintln!("twilight-main-menu open={} pointer_free={}",self.twilight_input.main_menu,self.twilight_pointer_free());
            }
            if self.frame_count==750 && std::env::var("TWILIGHT_DEMO_CONTROLS").as_deref()==Ok("settings") {
                eprintln!("twilight-settings page=maps open={}",self.panels.settings);
            }
        }
        if self.demo && world && std::env::var_os("TWILIGHT_OFFLINE_TEST").is_some() {
            if std::env::var("TWILIGHT_DEMO_CONTROLS").as_deref()==Ok("workspace") {
                if self.frame_count==830 {ui::twilight_screen::set_detached(&self.egui_ctx,true);}
                if self.frame_count==840 {eprintln!("twilight-inventory detached={} open={}",ui::twilight_screen::detached(&self.egui_ctx),self.panels.inventory);}
                if self.frame_count==850 {ui::twilight_screen::set_detached(&self.egui_ctx,false);self.panels.inventory=true;}
                if self.frame_count==860 {eprintln!("twilight-inventory combined={} open={}",!ui::twilight_screen::detached(&self.egui_ctx) && self.twilight_input.workspace==Some(0),self.panels.inventory);}
            }
            if self.frame_count==750 && std::env::var("TWILIGHT_DEMO_CONTROLS").as_deref()==Ok("quick-prefs") {
                eprintln!("twilight-quick-prefs open={} environment_locked={}",self.twilight_input.quick_prefs,self.world.eep.rlva_locked);
            }
        }
        // Deliberate offline actions for the Mac smoke captures. Never run
        // on a grid and never read or change the human's saved preferences.
        if self.demo && world && self.frame_count >= 720 && !self.twilight_input.demo_action_done {
            self.twilight_input.demo_action_done = true;
            match std::env::var("TWILIGHT_DEMO_CONTROLS").as_deref() {
                Ok("movement") => self.twilight_demo_movement(),
                Ok("pointer") => self.twilight_demo_pointer(),
                Ok("chat") => self.start_chat(),
                Ok("chat-hidden") => {},
                Ok("build") => self.twilight_toggle_build(),
                Ok("photo") => {
                    let key=Input::key(winit::keyboard::KeyCode::KeyP);
                    self.on_input(key.clone(),true); self.on_input(key,false);
                },
                Ok("main-menu") => { self.twilight_escape_pointer(); },
                Ok("quick-prefs") => {self.twilight_input.quick_prefs=true;},
                Ok("settings") => { self.panels.settings=true; self.options_ui.open(ui::options::Page::Maps,0); },
                Ok("workspace") => { self.twilight_select_screen(Some(0)); },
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

    /// Exercises real bindings and movement construction, only in the
    /// isolated offline demo. No OS key injection and no grid session.
    fn twilight_demo_movement(&mut self) {
        if !self.demo { return; }
        self.panels.inventory = false;
        self.panels.chat = false;
        self.panels.world_map = false;
        self.panels.settings = false;
        let focused = self.focused;
        self.focused = true;
        self.always_run = false;
        self.shift = true;
        self.twilight_shift_run(false);
        let run = self.twilight_input.shift_run && self.running();
        self.shift = false;
        self.twilight_shift_run(false);
        let released = !self.twilight_input.shift_run && !self.running();
        let crouch_key = Input::key(winit::keyboard::KeyCode::KeyC);
        self.on_input(crouch_key.clone(), true);
        self.update_move_input(false, 1.0 / 60.0);
        let crouch = self.input.down;
        self.on_input(crouch_key, false);
        let jump_key = Input::key(winit::keyboard::KeyCode::Space);
        self.on_input(jump_key.clone(), true);
        self.update_move_input(false, 1.0 / 60.0);
        let jump = self.input.up;
        self.on_input(jump_key, false);
        self.update_move_input(false, 1.0 / 60.0);
        if !self.camera.mouselook() { self.toggle_mouselook(); }
        let view_key = Input::key(winit::keyboard::KeyCode::KeyV);
        self.on_input(view_key.clone(), true);
        self.on_input(view_key.clone(), false);
        let third = !self.camera.mouselook();
        self.on_input(view_key.clone(), true);
        self.on_input(view_key.clone(), false);
        let first = self.camera.mouselook();
        // Confirm short steps survive a held key instead of reverting to
        // normal walking after the initial 0.25-second keyboard nudge.
        let w = Input::key(winit::keyboard::KeyCode::KeyW);
        self.settings.twilight_small_steps = true;
        self.world.agent.flying = false;
        self.on_input(w.clone(), true);
        self.fb_since = Some(Instant::now() - std::time::Duration::from_secs(1));
        self.update_move_input(false, 1.0 / 60.0);
        let small = self.input.forward && self.input.nudge_fb;
        let flags = self.world.agent.control_flags(&self.input, self.camera.mouselook());
        let wire = flags & aurora_net::control::NUDGE_AT_POS != 0 && flags & aurora_net::control::FAST_AT == 0;
        self.shift = true;
        self.update_move_input(false, 1.0 / 60.0);
        let override_run = self.running() && !self.input.nudge_fb;
        self.shift = false;
        self.on_input(w, false);
        self.update_move_input(false, 1.0 / 60.0);
        eprintln!("twilight-small-steps held={small} wire={wire} run={override_run}");
        // Capture the avatar in the third-person view too.
        self.on_input(view_key.clone(), true);
        self.on_input(view_key, false);
        self.focused = focused;
        eprintln!("twilight-movement run={run} released={released} crouch={crouch} jump={jump} third={third} first={first}");
    }

    fn twilight_demo_pointer(&mut self) {
        if !self.demo { return; }
        self.panels.inventory = false;
        self.panels.chat = false;
        self.panels.world_map = false;
        self.panels.settings = false;
        let focused = self.focused;
        self.focused = true;
        if !self.camera.mouselook() { self.toggle_mouselook(); }
        let before = (self.world.agent.yaw, self.world.agent.pitch);
        self.twilight_input.pointer_unlocked = true;
        self.set_mouselook_grab(false);
        self.cursor_pos = (80.0, 100.0);
        self.camera_mouse_delta(800.0, -500.0);
        self.twilight_input.pointer_unlocked = false;
        self.camera_mouse_delta(800.0, -500.0); // before capture is back
        self.set_mouselook_grab(true);
        self.camera_mouse_delta(800.0, -500.0); // warp
        self.camera_mouse_delta(-600.0, 400.0); // queued sample
        let preserved = (self.world.agent.yaw - before.0).abs() < 1e-6
            && (self.world.agent.pitch - before.1).abs() < 1e-6;
        self.camera_mouse_delta(2.0, -1.0); // fresh relative input
        let delta = (self.world.agent.yaw - before.0).abs();
        let relative = delta > 1e-6 && delta < 0.1;
        self.twilight_input.demo_expected_view = Some((self.world.agent.yaw, self.world.agent.pitch));
        self.focused = focused;
        eprintln!("twilight-pointer preserved={preserved} relative={relative}");
    }

    pub(super) fn twilight_shift_run(&mut self, typing: bool) {
        let allowed = self.settings.twilight_mmo_interface && self.in_world()
            && self.focused && self.vr_camera.is_none() && !typing
            && !self.ctrl && !self.alt && !self.command
            && !self.build.open && !self.panels.chat && !self.panels.inventory
            && !self.panels.world_map && !self.panels.settings && !self.panels.snapshot
            && !self.exit_prompt.open && !self.avatar_studio.active
            && !self.studio_transition.busy() && self.context_menu.is_none()
            && !egui::Popup::is_any_open(&self.egui_ctx)
            && self.media.focus.is_none() && !self.web_has_focus()
            && !self.world.agent.is_sitting() && !self.world.rlva.has("temprun");
        if self.twilight_input.hold_run(self.shift, allowed).is_some() {
            self.send(NetCommand::SetAlwaysRun(self.walk_run()));
        }
    }

    pub(super) fn twilight_clear_shift_run(&mut self) {
        if self.twilight_input.hold_run(false, false).is_some() {
            self.send(NetCommand::SetAlwaysRun(self.walk_run()));
        }
    }

    pub(super) fn twilight_toggle_view(&mut self) {
        if self.settings.twilight_mmo_interface && self.build.open { return; }
        self.twilight_input.pointer_unlocked = false;
        self.toggle_mouselook();
    }

    pub(super) fn twilight_pointer_free(&self) -> bool {
        self.settings.twilight_mmo_interface
            && (self.twilight_input.pointer_unlocked || self.twilight_ui_active())
    }

    fn twilight_ui_active(&self) -> bool {
            self.twilight_input.main_menu || self.twilight_input.quick_prefs || self.build.open || self.panels.chat || self.panels.inventory || self.panels.world_map || self.panels.settings || self.panels.snapshot
            || self.panels.people || self.panels.places || self.panels.search || self.panels.appearance
            || self.panels.gestures || self.panels.texture_library || self.panels.voice_controls
            || self.panels.about || self.panels.grid_status
            || self.imports.open || self.twilight_scripts_demo_open()
            || self.exit_prompt.open || self.avatar_studio.active || self.studio_transition.busy()
            || self.media.focus.is_some() || self.web_has_focus()
            || egui::Popup::is_any_open(&self.egui_ctx)
            || self.twilight_input.pointer_menu || self.context_menu.is_some()
    }

    pub(super) fn twilight_escape_pointer(&mut self) -> bool {
        if !self.settings.twilight_mmo_interface || !self.in_world() 
            || self.context_menu.is_some() || self.build.open
            || egui::Popup::is_any_open(&self.egui_ctx) { return false; }
        if self.twilight_input.quick_prefs {self.twilight_input.quick_prefs=false;return true;}
        if self.panels.settings { self.panels.settings=false; return true; }
        if self.twilight_input.workspace.is_some() { self.twilight_select_screen(None); return true; }
        if self.twilight_input.main_menu {
            self.twilight_input.main_menu = false;
        } else {
            self.twilight_input.main_menu = true;
        }
        self.twilight_input.pointer_unlocked = false;
        self.twilight_stop_held_movement();
        self.set_mouselook_grab(false);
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
        self.twilight_clear_shift_run();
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
        self.twilight_input.acoustic_closed = false;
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


impl App {
    pub(super) fn show_twilight_pace(&mut self, ctx: &egui::Context, p: &crate::theme::Palette) {
        if !self.in_world() || !self.settings.twilight_mmo_interface { return; }
        self.show_twilight_main_menu(ctx, p);
        self.show_twilight_quick_prefs(ctx, p);
        self.show_twilight_acoustics(ctx, p);
        if self.demo && self.frame_count == 750 {
            eprintln!("twilight-skin name={} bars={} inventory={}", self.skin.name, self.settings.classic_bars, self.settings.classic_inventory);
        }
        if self.twilight_input.workspace.is_some() || self.twilight_input.main_menu || self.panels.settings || self.panels.snapshot {return;}
        let work = ui::layout::work_area(ctx);
        let mut changed = false;
        egui::Area::new(egui::Id::unique("twilight-pace"))
            .fixed_pos(egui::pos2((work.right() - 310.0).max(work.left()), work.bottom() - 33.0))
            .show(ctx, |ui| {
                egui::Frame::NONE.fill(p.bar).inner_margin(egui::Margin::symmetric(7, 4)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(aurora_i18n::tr!("twilight-pace"));
                        egui::ComboBox::from_id_salt("twilight-pace-choice")
                            .selected_text(aurora_i18n::text(if self.settings.twilight_small_steps { "twilight-small-steps" } else { "twilight-normal-walk" }))
                            .show_ui(ui, |ui| {
                                changed |= ui.selectable_value(&mut self.settings.twilight_small_steps, true, aurora_i18n::tr!("twilight-small-steps")).changed();
                                changed |= ui.selectable_value(&mut self.settings.twilight_small_steps, false, aurora_i18n::tr!("twilight-normal-walk")).changed();
                            });
                        ui.small(format!("{:.1} m/s", self.world.agent.velocity.truncate().length()));
                    });
                }).response.on_hover_text(aurora_i18n::tr!("twilight-pace-help"));
            });
        if changed && !self.demo { self.settings.save(); }
    }
}

impl App {
    fn show_twilight_acoustics(&mut self, ctx: &egui::Context, p: &crate::theme::Palette) {
        if !self.build.open || self.twilight_input.acoustic_closed { return; }
        let selected: Vec<_> = self.build.selection.iter()
            .filter_map(|key| self.world.objects.index_of(key))
            .filter_map(|i| self.world.objects.get(i))
            .map(|o| o.full_id).collect();
        let mut changed = false;
        let mut open = true;
        ui::widgets::Floater::new("twilight-acoustics", aurora_i18n::tr!("twilight-acoustic-title"),
            egui::pos2(350.0, 100.0), egui::vec2(290.0, 145.0)).show(ctx, p, &mut open, |ui| {
                ui.small(aurora_i18n::tr!("twilight-acoustic-help"));
                if selected.is_empty() { ui.label(aurora_i18n::tr!("twilight-acoustic-select")); return; }
                let mut material = selected.first().and_then(|id| self.settings.twilight_acoustic_materials.get(id)).copied().unwrap_or(0);
                let labels = [aurora_i18n::tr!("twilight-acoustic-off"), "Glass", "Stone", "Metal", "Wood"];
                egui::ComboBox::from_id_salt("twilight-acoustic-material")
                    .selected_text(labels[usize::from(material).min(4)])
                    .show_ui(ui, |ui| {
                        for (value, label) in labels.iter().enumerate() {
                            changed |= ui.selectable_value(&mut material, value as u8, *label).changed();
                        }
                    });
                if changed {
                    for id in &selected {
                        if material == 0 { self.settings.twilight_acoustic_materials.remove(id); }
                        else { self.settings.twilight_acoustic_materials.insert(*id, material); }
                    }
                    if material != 0 { self.settings.audio.sound_reverb = true; }
                }
                ui.small(format!("{} selected", selected.len()));
            });
        if !open { self.twilight_input.acoustic_closed = true; }
        if changed && !self.demo { self.settings.save(); }
    }
}
