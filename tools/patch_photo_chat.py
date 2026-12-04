"""Keep Conversations and incoming chat available while composing a photo."""
from textwrap import indent, dedent


def apply(root, read, write, edit):
    path = "crates/aurora-viewer/src/app.rs"
    source = read(path)

    def section(start, end):
        first = source.index(start)
        return source[first:source.index(end, first)]

    conversations = section("                open_conversations_for_focus(&ctx", "                t = self.ui_parts.lap(Part::UiChat")
    people = section("                // (and those of Conversations", "                t = self.ui_parts.lap(Part::UiPeople")
    conversation_body = dedent(conversations).replace(
        "if self.settings.contacts.torn_off {",
        "if !photo && self.settings.contacts.torn_off {",
    ).replace("&mut a);", "a);").replace("voice: &voice_levels,", "voice: voice_levels,")
    people_body = dedent(people[people.index("                    match pa"):people.rindex("                }")])
    methods = """    fn draw_conversations(
        &mut self,
        ctx: &egui::Context,
        p: &crate::theme::Palette,
        voice_levels: &std::collections::HashMap<uuid::Uuid, (f32, bool)>,
        a: &mut UiActions,
        photo: bool,
    ) -> Vec<ui::people::PeopleAction> {
        let icons = &self.skin.icons;
""" + indent(conversation_body, "        ") + """        contacts_people
    }

    fn on_people_action(&mut self, ctx: &egui::Context, pa: ui::people::PeopleAction, a: &mut UiActions) {
""" + indent(people_body.replace("toggle_floater(&ctx,", "toggle_floater(ctx,"), "        ") + """    }

    fn draw_photo_chat(
        &mut self,
        ctx: &egui::Context,
        p: &crate::theme::Palette,
        voice_levels: &std::collections::HashMap<uuid::Uuid, (f32, bool)>,
        a: &mut UiActions,
    ) {
        let screen = ctx.content_rect();
        ui::layout::set_work_area(ctx, screen);
        ui::layout::set_move_area(ctx, screen);
        egui::Area::new(egui::Id::unique("photo_conversations"))
            .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(14.0, -14.0))
            .show(ctx, |ui| {
                if ui.button(aurora_i18n::tr!("common-conversations")).clicked() {
                    self.start_chat();
                }
            });
        for action in self.draw_conversations(ctx, p, voice_levels, a, true) {
            self.on_people_action(ctx, action, a);
        }
        if !ui::chat::nearby_chat_shown(ctx, &self.chat_ui, self.panels.chat) {
            ui::chat::toasts(
                ctx, p, &self.world, &self.avatar_pics,
                &mut self.chat_ui.wanted_names, &mut self.chat_ui.wanted_pics,
                screen.bottom() - 48.0, self.settings.chat_toast_seconds,
                self.settings.chat_console_max_lines.min(5), self.settings.chat_timestamps_nearby,
                true, !self.settings.classic_chat_lines,
                self.chat_ui.compact_automated, true,
                self.settings.chat_corner_ims && !self.world.status.dnd,
            );
        }
    }

"""
    # The extracted code originally receives owned locals in draw_ui.
    methods = methods.replace("&ctx,", "ctx,").replace("&p,", "p,").replace("&ctx)", "ctx)")
    edit(path, conversations, "                let contacts_people = self.draw_conversations(&ctx, &p, &voice_levels, &mut a, false);\n")
    edit(path, people, """                for pa in people.into_iter().chain(contacts_people) {
                    self.on_people_action(&ctx, pa, &mut a);
                }
""")
    edit(path, "    fn draw_ui(&mut self", methods + "    fn draw_ui(&mut self")
    edit(path, "                // the full-frame photo view: the world and its own strip only", "                // Keep photo tools and Conversations over the full-frame view.")
    edit(path, "                    // the exit's question still shows over the photo mode", """                    if !self.snapshots.reel.quick.is_open() {
                        self.draw_photo_chat(&ctx, &p, &voice_levels, &mut a);
                    }
                    // the exit's question still shows over the photo mode""")

    snapshot = "crates/aurora-viewer/src/app/snapshot.rs"
    edit(snapshot, "    free_flying: bool,", "    pub(super) free_flying: bool,")
    edit(snapshot, "    pub(super) fov_before: Option<f32>,", """    pub(super) fov_before: Option<f32>,
    pub(super) photo_mouselook_before: Option<bool>,""")
    edit(snapshot, "            fov_before: None,", "            fov_before: None,\n            photo_mouselook_before: None,")
    edit(snapshot, """    /// instead of resetting the camera. In the viewfinder: a menu open
    /// closes, the free camera comes back, the first person view ends, then
    /// the photo mode closes.""", """    /// instead of resetting the camera. In the viewfinder, cancel pending
    /// photo actions or close its menus before leaving the mode.""")
    edit(snapshot, """            } else if self.camera.free().is_some() {
                self.snapshots.ui.free.on = false;
                self.photo_free_camera();
            } else if self.camera.mouselook() {
                self.toggle_mouselook();
            } else {
                self.panels.snapshot = false;
            }""", """            } else {
                self.panels.snapshot = false;
            }""")
    viewfinder = "crates/aurora-viewer/src/app/viewfinder.rs"
    edit(viewfinder, "        self.camera_presets_demo(renderer.size());", """        self.camera_presets_demo(renderer.size());
        if !self.in_world() {
            self.snapshots.photo_mouselook_before = None;
        } else if self.photo_full_frame() {
            self.snapshots.photo_mouselook_before.get_or_insert(self.camera.mouselook());
        } else if let Some(first_person) = self.snapshots.photo_mouselook_before.take() {
            if self.camera.free().is_some() && self.snapshots.free_flying && !self.director.free {
                self.snapshots.ui.free.on = false;
                self.photo_free_camera();
            }
            if self.vr_mode.is_none()
                && first_person != self.camera.mouselook()
                && !self.world.rlva.camera_view_held()
            {
                self.toggle_mouselook();
            }
        }""")

    edit(path, "                    // the photo viewfinder's keys (the shutter, its menu…)", """                    // Plain Enter opens chat when the photo has the keyboard.
                    if self.photo_full_frame()
                        && pressed && !ke.repeat
                        && matches!(code, KeyCode::Enter | KeyCode::NumpadEnter)
                        && !mods.shift && !mods.ctrl && !mods.alt
                        && behind.is_none()
                        && self.egui_ctx.memory(|m| m.top_modal_layer()).is_none()
                        && !self.egui_ctx.egui_wants_keyboard_input()
                        && !egui::Popup::is_any_open(&self.egui_ctx)
                        && self.snapshots.vf.countdown.is_none()
                    {
                        self.start_chat();
                        self.down.remove(&Input::key(code));
                        return;
                    }
                    // the photo viewfinder's keys (the shutter, its menu…)""")
    edit(viewfinder, """        if matches!(code, KeyCode::Enter | KeyCode::NumpadEnter) {
            if pressed && !repeat {""", """        if matches!(code, KeyCode::Enter | KeyCode::NumpadEnter) {
            if pressed && !mods.shift && self.snapshots.vf.countdown.is_none() {
                return false;
            }
            if pressed && !repeat {""")
    edit(viewfinder, "    /// Enter is the shutter (held: the focus); Tab (and Q when no shortcut", "    /// Shift+Enter is the shutter (held: the focus); Tab (and Q when no shortcut")
    edit(path, "                    if !self.snapshots.reel.quick.is_open() {\n                        self.draw_photo_chat", """                    let capturing_ui = self.snapshots.capturing.is_some_and(|capture| capture.interface);
                    if !capturing_ui && !self.snapshots.reel.quick.is_open() {
                        self.draw_photo_chat""")
    for language, enter in [("en", "Enter"), ("fr", "Entrée"), ("ja", "Enter")]:
        locale = f"crates/aurora-i18n/locales/{language}.ftl"
        for key in ("shutter-tip", "hint-enter", "help-enter-down", "help-enter-up", "cheat-enter-key"):
            line = next(row for row in read(locale).splitlines() if row.startswith(f"photo-vf-{key} = "))
            edit(locale, line, line.replace(enter, f"Shift+{enter}", 1))
