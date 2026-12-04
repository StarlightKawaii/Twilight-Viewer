"""Keep chat input inside its conversation and distinguish automated messages."""


def apply(root, read, write, edit):
    src = "crates/aurora-viewer/src/"
    app, chat = "app.rs", "ui/chat.rs"

    def change(path, old, new):
        edit(src + path, old, new)

    def section(path, start, end, replacement):
        text = read(src + path)
        left = text.index(start)
        right = text.index(end, left)
        change(path, text[left:right], replacement)

    change("settings.rs", "    pub chat_corner_ims: bool,", """    pub chat_corner_ims: bool,
    /// Close the current conversation window after keyboard submission.
    pub chat_enter_closes: bool,""")
    change("settings.rs", "            chat_corner_ims: true,", """            chat_corner_ims: true,
            chat_enter_closes: false,""")
    change(chat, "    pub enter_last_field: bool,", "    pub enter_last_field: bool,\n    pub enter_closes: bool,")
    section(app, "    /// Enter from the world (start_chat", "    /// `AURORA_DEMO_BARS=windowenter", """    /// Enter from the world restores the conversation and focuses its editor.
    fn start_chat(&mut self) {
        self.twilight_panel_pointer();
        let twilight = self.settings.uses_twilight_chat();
        self.twilight_input.chat_requested = twilight;
        let world = &self.world;
        self.chat_ui.focus_dialogue(&self.egui_ctx, &mut self.panels.chat, twilight, |id| {
            world.social.has_session(id) || world.groups.sessions.contains_key(id)
        });
    }

""")
    change(app, "if !self.twilight_close_chat() { self.twilight_start_chat(); }", "if !self.twilight_close_chat() { self.start_chat(); }")
    frame = "app/twilight.rs"
    section(frame, "    pub(super) fn twilight_start_chat", "    pub(super) fn twilight_close_chat", "")
    change(frame, """        if ui::twilight_chat_focus::take_return(&self.egui_ctx) && twilight_chat {
            self.twilight_input.chat_requested=false;
            self.twilight_input.pointer_unlocked=false;
            self.chat_ui.let_keyboard_go();
        }
""", "")
    change(app, "demo_chat_bar.chat_bar.unwrap_or(self.settings.chat_bar)", "demo_chat_bar.chat_bar.unwrap_or(crate::settings::ChatBar::ConversationsOnly)")
    change(app, "self.dock_layout.of(&self.skin.layout, self.settings.chat_bar.hides())", "self.dock_layout.of(&self.skin.layout, self.chat_ui.bar_mode.hides())")
    change(app, """                if self.settings.uses_twilight_chat() {
                    self.chat_ui.bar_mode = crate::settings::ChatBar::ConversationsOnly;
                    if !self.twilight_input.chat_requested { self.chat_ui.focus_request = false; }
                }""", """                if self.settings.uses_twilight_chat() && self.chat_ui.focus_request {
                    self.twilight_input.chat_requested = true;
                }""")
    change(app, "                self.chat_ui.enter_toggles = ", "                self.chat_ui.enter_closes = self.settings.chat_enter_closes;\n                self.chat_ui.enter_toggles = ")
    change(chat, "    /// \"Conversations window only\" (#2696), once a frame", """    pub fn focus_dialogue(
        &mut self,
        ctx: &egui::Context,
        open: &mut bool,
        twilight: bool,
        exists: impl Fn(&uuid::Uuid) -> bool,
    ) {
        let mut target = self.selected.filter(&exists);
        if self.enter_last_field && let ChatField::Conversation(last) = self.last_field
            && last.as_ref().is_none_or(&exists)
        {
            target = last;
        }
        self.focus_request = false;
        if self.popped.raise(target, true) {
            if twilight {
                super::notifications::open_conversations(ctx, open);
            }
            return;
        }
        self.selected = target;
        self.contacts = false;
        self.show_profile = false;
        self.conv_focus_request = true;
        super::notifications::open_conversations(ctx, open);
        super::widgets::bring_floater_front(ctx, "conversations");
    }

    fn finish_dialogue_enter(&mut self, response: &egui::Response, send_clicked: bool) {
        if super::twilight_chat_focus::return_after_enter(&response.ctx, self.enter_closes, send_clicked) {
            self.let_keyboard_go();
            self.emoji_open = false;
            self.gif_open = false;
            response.surrender_focus();
        } else {
            response.request_focus();
        }
    }

    /// "Conversations window only" (#2696), once a frame""")
    section(chat, "        let local = st.selected.is_none();\n        if crate::ui::twilight_chat_focus::return_after_enter", "    }\n    st.typing_field =", "        st.finish_dialogue_enter(&resp, send_clicked);\n")
    section("ui/chat/compose.rs", "                if crate::ui::twilight_chat_focus::return_after_enter", "            }\n            st.typing_field", "                st.finish_dialogue_enter(&resp, send_clicked);\n")
    change(chat, "    docking::target(ctx, *open && !minimized", """    if super::twilight_chat_focus::take_return(ctx) {
        *open = false;
    }
    docking::target(ctx, *open && !minimized""")
    change("ui/chat/popout.rs", "        WINDOW.with(|cell| cell.set(None));", """        if crate::ui::twilight_chat_focus::take_return(ctx) {
            w.hidden = true;
        }
        WINDOW.with(|cell| cell.set(None));""")
    focus = "ui/twilight_chat_focus.rs"
    change(focus, "//! Enter returns keyboard/camera control while the chat window stays visible.", "//! Track a keyboard close request until the owning conversation consumes it.")
    change(focus, "ctx: &Context, mmo: bool, send_clicked", "ctx: &Context, close_enabled: bool, send_clicked")
    change(focus, "if !mmo || send_clicked", "if !close_enabled || send_clicked")
    prefs = "ui/options/pages/chat.rs"
    change(prefs, '                cx.toggle(tr!("twilight-chat-private-preview")', '''                cx.toggle(tr!("twilight-chat-enter-closes"), tr!("twilight-chat-enter-closes-help"), &field!(chat_enter_closes));
                cx.toggle(tr!("twilight-chat-private-preview")''')
    section(prefs, '                cx.toggle(\n                    tr!("ui-options-chat-keep-focus")', '                cx.toggle(\n                    tr!("ui-options-chat-enter-last-field")', "")
    section(prefs, '                // AutohideChatBar (Chat', '                // ConsoleMaxLines', "")
    for lang, label, help_text in (
        ("en", "Enter closes chat", "After sending with Enter, close the conversation window. Turn off to keep typing."),
        ("fr", "Entrée ferme le chat", "Fermer la conversation après un envoi avec Entrée. Désactivez pour continuer à écrire."),
        ("ja", "Enter キーでチャットを閉じる", "Enter キーで送信した後、会話を閉じます。オフにすると続けて入力できます。"),
    ):
        path = f"crates/aurora-i18n/locales/{lang}.ftl"
        write(path, read(path) + f"twilight-chat-enter-closes = {label}\ntwilight-chat-enter-closes-help = {help_text}\n")

    # Keep filtering, RLVa name masking, search, selection and menus in their
    # existing places. Only conversation transcripts use this presentation.
    change(chat, "                    match &mut rows {\n                        Rows::Classic", """                    if line.kind.is_automated() {
                        if let Some((y, m, d)) = row.look.marker {
                            date_marker(ui, p, y, m, d);
                        }
                        if row.look.new && matches!(&rows, Rows::Thread(_)) {
                            thread::new_separator(ui, p);
                        }
                        let times = match &rows {
                            Rows::Thread(thread) => thread.times,
                            Rows::Classic(_) => timestamps,
                        };
                        object_row::centered(ui, &mut env, line, mark, times);
                    } else {
                        match &mut rows {
                        Rows::Classic""")
    change(chat, "                        Rows::Classic(_) => draw_line", "                            Rows::Classic(_) => draw_line")
    change(chat, "                        Rows::Thread(th) => thread::draw", "                            Rows::Thread(th) => thread::draw")
    change(chat, "                    }\n                    ui.set_opacity(opacity);", "                        }\n                    }\n                    ui.set_opacity(opacity);")
    change(chat, "    let search = st.searches.entry(st.selected).or_default();\n    let filter", "    let timestamps = if st.selected.is_none() { st.timestamps_nearby } else { st.timestamps_im };\n    let search = st.searches.entry(st.selected).or_default();\n    let filter")
    change("ui/chat/thread.rs", "fn new_separator(", "pub(super) fn new_separator(")
    change("ui/chat/bubbles.rs", "fn text_width(", "pub(super) fn text_width(")
    change("ui/chat/object_row.rs", "pub(super) fn draw(ui:", """pub(super) fn centered(ui: &mut egui::Ui, env: &mut LineEnv, line: &ChatLine, mark: Option<Mark>, times: bool) {
    let available = ui.available_width().max(1.0);
    let limit = (available * 0.9 - 12.0).max(1.0);
    let size = chat_size(ui.ctx(), TEXT);
    let name_width = if line.kind == ChatKind::System {
        0.0
    } else {
        let name = sender_name(env.world, env.own_name, line);
        super::bubbles::text_width(ui, &name, size, limit * 0.35) + GAP
    };
    let stamp = if times { time_galley(ui.painter(), env.p, line).size().x + GAP } else { 0.0 };
    let width = (ICON + GAP * 2.0 + name_width + stamp + RIGHT
        + super::bubbles::text_width(ui, &line.text, size, limit).max(40.0)).min(limit);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(((available - width - 12.0) * 0.5).max(0.0));
        egui::Frame::new()
            .fill(env.p.raised.gamma_multiply(0.45))
            .corner_radius(ui.visuals().widgets.inactive.corner_radius)
            .inner_margin(egui::Margin::symmetric(6, 2))
            .show(ui, |ui| {
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_width(width);
                    draw(ui, env, line, mark, Place { icon_center: 0.0, text_left: 0.0, time_column: None }, times);
                    if line.kind != ChatKind::System && !env.compact_automated {
                        super::previews::cards(ui, env, line, &line.text);
                    }
                });
            });
    });
}

pub(super) fn draw(ui:""")

    change(chat, "    twilight_mode: twilight::Mode,\n", "")
    section(chat, "        if st.twilight_mmo {\n            super::twilight_workflow_controls::padded", "            let env = workspace::Env", "        if st.twilight_mmo || style.workspace() {\n")
    change("ui/chat/workspace.rs",
           "            pane(ui, p, icons, emoji, pics, images, gestures, world, st, actions, compact, narrow, h);",
           """            if st.twilight_mmo {
                super::twilight::show(ui, p, icons, emoji, pics, gestures, world, st, actions);
            } else {
                pane(ui, p, icons, emoji, pics, images, gestures, world, st, actions, compact, narrow, h);
            }""")
    workspace = "ui/chat/workspace.rs"
    change(workspace, "    let column = ease(", "    let column = if st.twilight_mmo { sidebar::RAIL } else { ease(")
    change(workspace, "        st.layout_dragged,\n    );\n    // the entries", "        st.layout_dragged,\n    ) };\n    // the entries")
    change(chat, "        if self.column.rail(self.layout_narrow.unwrap_or(false)) {", "        if self.twilight_mmo || self.column.rail(self.layout_narrow.unwrap_or(false)) {")
    sidebar = "ui/chat/sidebar.rs"
    change(sidebar, "    if rail {\n        // the rail's head", """    if st.twilight_mmo {
        super::twilight::people(ui, p, world, actions);
    } else if rail {
        // the rail's head""")
    change(sidebar, "    Group(Option<&'a egui::TextureHandle>),", "    Group(Option<&'a egui::TextureHandle>),\n    GroupDisc(Option<&'a egui::TextureHandle>),")
    change(sidebar, "                        Kind::Group => Icon::Group", """                        Kind::Group | Kind::Conference if st.twilight_mmo => Icon::GroupDisc(insignia.and_then(|i| images.get(&i))),
                        Kind::Group => Icon::Group""")
    change(sidebar, "        Icon::Group(insignia) => paint_group_picture", """        Icon::GroupDisc(pic) => {
            if pic.is_some() {
                crate::ui::widgets::avatar_disc(ui, p, rect, *pic, name, false);
            } else {
                ui.painter().circle_filled(rect.center(), rect.width() * 0.5, p.raised);
                super::thread::paint_icon(ui.painter(), "users-group",
                    egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(GLYPH)), p.violet_pale);
            }
        }
        Icon::Group(insignia) => paint_group_picture""")
    for lang, label in (("en", "Nearby people · choose to IM"), ("fr", "Personnes à proximité · envoyer un MP"), ("ja", "近くの人を選んで IM を開始")):
        path = f"crates/aurora-i18n/locales/{lang}.ftl"
        write(path, read(path) + f"twilight-chat-nearby-people = {label}\n")
    write(src + "ui/chat/twilight.rs", (root / "overlay/twilight_chat.rs").read_text())
