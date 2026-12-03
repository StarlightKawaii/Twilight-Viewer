"""Apply the chat presentation changes after composing the Twilight shell."""


def apply(root, read, write, edit):
    viewer = "crates/aurora-viewer/src/"

    def change(path, old, new):
        edit(viewer + path, old, new)

    settings = "settings.rs"
    change(settings, "impl Settings {", """impl Settings {
    pub(crate) fn uses_twilight_chat(&self) -> bool {
        self.twilight_mmo_interface && self.chat_style == ChatStyle::Aurora
    }
""")
    change(settings, "    pub chat_toast_seconds: f32,", """    pub chat_toast_seconds: f32,
    /// Show live direct and group messages in the closed chat corner.
    pub chat_corner_ims: bool,""")
    change(settings, "            chat_toast_seconds: 20.0,", """            chat_toast_seconds: 20.0,
            chat_corner_ims: true,""")

    app = "app.rs"
    frame = "app/twilight.rs"
    change(frame, "        if ui::twilight_chat_focus::take_return(&self.egui_ctx) && self.settings.twilight_mmo_interface {", """        let twilight_chat = self.settings.uses_twilight_chat();
        if self.chat_ui.twilight_mmo != twilight_chat {
            self.twilight_input.chat_requested = twilight_chat && self.panels.chat;
            self.chat_ui.twilight_mmo = twilight_chat;
        }
        if ui::twilight_chat_focus::take_return(&self.egui_ctx) && twilight_chat {""")
    change(frame, "            self.chat_ui.twilight_mmo = true;\n", "")
    change(frame, "        } else {\n            self.chat_ui.twilight_mmo = false;\n        }", "        }")
    change(frame, "if !self.settings.twilight_mmo_interface || !self.panels.chat", "if !self.settings.uses_twilight_chat() || !self.panels.chat")
    change(app, "if self.settings.twilight_mmo_interface { self.twilight_start_chat();", "if self.settings.uses_twilight_chat() { self.twilight_start_chat();")
    change(app, "BarAction::TwilightChat => { if !self.twilight_close_chat() { self.start_chat(); } }", """BarAction::TwilightChat => {
                if self.settings.uses_twilight_chat() {
                    if !self.twilight_close_chat() { self.twilight_start_chat(); }
                } else {
                    self.twilight_panel_pointer();
                    ui::widgets::toggle_floater(&self.egui_ctx, "conversations", &mut self.panels.chat);
                }
            }""")
    change(app, "                let autohide_chat_bar = self.chat_ui.bar_mode.hides();\n", "")
    change(app, "if self.settings.twilight_mmo_interface {\n                    self.chat_ui.bar_mode", "if self.settings.uses_twilight_chat() {\n                    self.chat_ui.bar_mode")
    change(app, "                self.chat_ui.follow_bar_mode", "                let autohide_chat_bar = self.chat_ui.bar_mode.hides();\n                self.chat_ui.follow_bar_mode")
    for target in ("self.panels.chat = false;", "open = false;"):
        change(app, "if self.settings.twilight_mmo_interface && !self.twilight_input.chat_requested { " + target,
               "if self.settings.uses_twilight_chat() && !self.twilight_input.chat_requested { " + target)
    change(app, "                self.chat_ui.twilight_mmo = self.settings.twilight_mmo_interface;\n", "")
    change(app, "if !open && self.settings.twilight_mmo_interface { self.twilight_input.chat_requested", "if !open && self.settings.uses_twilight_chat() { self.twilight_input.chat_requested")
    change(app, """                        if self.settings.twilight_mmo_interface {
                            // Keep the latest few messages readable in a quiet
                            // scene; Enter opens the complete history and input.
                            f32::INFINITY
                        } else if crate::demo::chat_volume_comparison() {""", """                        if self.demo && crate::demo::chat_volume_comparison() {""")
    change(app, "self.settings.chat_console_max_lines.clamp(1, 5)", "self.settings.chat_console_max_lines.min(5)")
    change(app, "self.settings.twilight_mmo_interface || !(self.settings.classic_chat_lines || crate::demo::chat_lines_scenario() == Some(true)),",
           "!(self.settings.classic_chat_lines || crate::demo::chat_lines_scenario() == Some(true)),")
    change(app, "                        residents,\n                    );", """                        residents,
                        self.settings.chat_corner_ims && !self.world.status.dnd && (!self.panels.chat || ui::widgets::floater_minimized(&ctx, "conversations")),
                    );""")
    change(app, "if (self.settings.twilight_mmo_interface && !self.panels.chat && !self.twilight_input.chat_requested)",
           'if (self.settings.twilight_mmo_interface && (!self.panels.chat || ui::widgets::floater_minimized(&ctx, "conversations")))')
    change(app, "                        ui::chat::ConvAction::Local(out)", """                        ui::chat::ConvAction::ChatSettings => {
                            self.panels.settings = true;
                            self.options_ui.open(ui::options::Page::Chat, 0);
                            ui::widgets::bring_floater_front(&ctx, ui::options::WINDOW);
                        }
                        ui::chat::ConvAction::Local(out)""")

    chat = "ui/chat.rs"
    change(chat, "    pub twilight_mmo: bool,", "    pub twilight_mmo: bool,\n    twilight_tools: bool,")
    change(chat, "pub enum ConvAction {", "pub enum ConvAction {\n    ChatSettings,")
    change(chat, "    let mut tear_off = false;", "    let mut chat_settings = false;\n    let mut toggle_tools = false;\n    let mut tear_off = false;")
    change(chat, '        // MMO conversations stay in this tabbed panel.', '''        floater = floater.action("dots", aurora_i18n::tr!("twilight-chat-tools"), &mut toggle_tools);''')
    change(chat, "    popout::share(ctx, &st.popped);", '''    floater = floater.action("settings", aurora_i18n::tr!("twilight-chat-settings"), &mut chat_settings);
    popout::share(ctx, &st.popped);''')
    change(chat, "    if tear_off {", """    if chat_settings {
        actions.push(ConvAction::ChatSettings);
    }
    if toggle_tools {
        st.twilight_tools = !st.twilight_tools;
    }
    if tear_off {""")
    change(chat, "super::twilight_workflow_controls::padded(ui,12.0,|ui| {\n                ui.spacing_mut().item_spacing=egui::vec2(8.0,8.0);",
           "super::twilight_workflow_controls::padded(ui, 5.0, |ui| {\n                ui.spacing_mut().item_spacing = egui::vec2(5.0, 3.0);")
    change(chat, "    header::show(ui, p, icons, pics, world, st, actions);\n    ui.add_space(4.0);",
           """    let searching = st.searches.get(&st.selected).is_some_and(|s| s.find.is_some() || s.filter.is_some());
    if !st.twilight_mmo || st.twilight_tools || searching {
        header::show(ui, p, icons, pics, world, st, actions);
        ui.add_space(4.0);
    }""")
    change(chat, "        _ if style.workspace() => aurora_i18n::tr!(\"common-conversations\").to_owned(),",
           """        Some(id) if st.twilight_mmo => sidebar::tab_title(world, &id),
        _ if style.workspace() => aurora_i18n::tr!("common-conversations").to_owned(),""")
    change(chat, "    residents: bool,\n) {\n    if cards", "    residents: bool,\n    previews: bool,\n) {\n    if cards")
    change(chat, "            residents,\n        );\n        return;", "            residents,\n            previews,\n        );\n        return;")
    change(chat, "console::recent(world, now, seconds, max_lines, residents, |line|", "console::recent(world, now, seconds, max_lines, residents, previews, |line|")
    change(chat, "                        40,\n                        false,\n                        true,\n                        false,\n                        false,\n                        true,",
           "                        40,\n                        false,\n                        true,\n                        false,\n                        false,\n                        true,\n                        false,")
    change("ui/notification_center/presence/tests.rs", "                !classic,\n                false,\n                true,\n            );",
           "                !classic,\n                false,\n                true,\n                false,\n            );")

    prefs = "ui/options/pages/chat.rs"
    start = "                cx.slider(\n                    tr!(\"ui-options-chat-bubble-duration\"),"
    text = read(viewer + prefs)
    slider = text[text.index(start):text.index("                // ConsoleMaxLines", text.index(start))]
    change(prefs, slider, "")
    change(prefs, '            cx.group(tr!("common-nearby-chat"), |cx| {', '''            cx.group(tr!("twilight-chat-settings"), |cx| {
                use crate::settings::ChatStyle;
                cx.wide().choice(
                    tr!("ui-options-aurora-conversations"),
                    tr!("twilight-chat-style-help"),
                    &field!(chat_style),
                    &[
                        (ChatStyle::Aurora, tr!("ui-options-aurora-workspace"), true),
                        (ChatStyle::Compact, tr!("ui-options-aurora-compact"), true),
                        (ChatStyle::Bubbles, tr!("ui-options-aurora-bubbles"), true),
                        (ChatStyle::Legacy, tr!("ui-options-aurora-lines"), false),
                    ],
                );
                cx.slider(
                    tr!("twilight-chat-fade"),
                    tr!("twilight-chat-fade-help"),
                    &field!(chat_toast_seconds),
                    0.0..=60.0,
                    " s",
                );
                cx.toggle(tr!("twilight-chat-private-preview"), "", &field!(chat_corner_ims));
            });
            cx.group(tr!("common-nearby-chat"), |cx| {''')
    # Capture only accepted, live incoming messages. Never append a private
    # preview to nearby chat, transcripts, notifications, or the speech bubbles.
    world = "world/mod.rs"
    change(world, "    pub chat: VecDeque<ChatLine>,", """    pub chat: VecDeque<ChatLine>,
    pub(crate) corner_previews: VecDeque<ChatLine>,""")
    change(world, "            chat: VecDeque::new(),", "            chat: VecDeque::new(),\n            corner_previews: VecDeque::new(),")
    change(world, "            self.conversation_push(im.from_agent_id, line, true);",
           "            self.preview_received_im(im.from_agent_id, &line, im.offline);\n            self.conversation_push(im.from_agent_id, line, true);")
    groups = "world/groups.rs"
    change(groups, "            self.session_push(session, l, true);\n            // sessionAdded",
           "            self.preview_received_im(session, &l, inv.offline);\n            self.session_push(session, l, true);\n            // sessionAdded")
    change(groups, "        self.session_push(session, l, true);\n        true", "        self.preview_received_im(session, &l, im.offline);\n        self.session_push(session, l, true);\n        true")
    change(world, "    fn on_im(&mut self, mut im: InstantMessage) {", '''    fn preview_received_im(&mut self, session: Uuid, line: &ChatLine, offline: bool) {
        if offline || self.status.dnd || line.source == self.agent_id || line.source.is_nil()
            || self.mutes.text_muted(&line.source, &line.from) || line.text.is_empty() {
            return;
        }
        let label = if self.is_group_session(&session) { self.session_title(&session) } else { line.from.clone() };
        let mut preview = ChatLine {
            time: line.time,
            text: format!("{label} > {}", line.text),
            from: String::new(),
            kind: ChatKind::System,
            source: Uuid::nil(),
            origin: Origin::Live,
            speaker: Default::default(),
            blocked: false,
            beyond_range: false,
        };
        self.rlva_freeze_line(names::NameScope::World, &mut preview);
        // Chat preferences allow at most 50 visible rows.
        if self.corner_previews.len() >= 50 { self.corner_previews.pop_front(); }
        self.corner_previews.push_back(preview);
    }

    fn on_im(&mut self, mut im: InstantMessage) {''')
    change("world/transcripts.rs", "        self.chat.clear();\n        self.chat_objects.clear();", "        self.chat.clear();\n        self.corner_previews.clear();\n        self.chat_objects.clear();")

    console = "ui/chat/console.rs"
    change(console, "    residents: bool,\n    mut rows:", "    residents: bool,\n    previews: bool,\n    mut rows:")
    change(console, "    residents: bool,\n) {\n    let now", "    residents: bool,\n    previews: bool,\n) {\n    let now")
    change(console, "recent(world, now, seconds, max_lines, residents, |line|", "recent(world, now, seconds, max_lines, residents, previews, |line|")
    change(console, "    for line in world\n        .chat", "    let nearby = world\n        .chat")
    change(console, """        .filter(|l| now.duration_since(l.time).map(|d| d.as_secs_f32() < seconds).unwrap_or(false))
    {
        let count""", """        .filter(|l| now.duration_since(l.time).is_ok_and(|age| age.as_secs_f32() < seconds));
    let private = world.corner_previews.iter().rev()
        .take(if previews { max_lines as usize } else { 0 })
        .filter(|l| now.duration_since(l.time).is_ok_and(|age| age.as_secs_f32() < seconds));
    let mut nearby = nearby.peekable();
    let mut private = private.peekable();
    while remaining > 0 {
        let line = match (nearby.peek(), private.peek()) {
            (Some(a), Some(b)) if a.time >= b.time => nearby.next(),
            (_, Some(_)) => private.next(),
            (Some(_), None) => nearby.next(),
            (None, None) => break,
        }.expect("peeked chat line");
        let count""")
    change(console, "                                    compact,\n                                    true,", "                                    compact,\n                                    true,\n                                    false,")
    for before in ["20.0, 2, false", "20.0, 2, true", "0.0, 40, true", "20.0, 0, true", "20.0, 1, true"]:
        change(console, "recent(&world, now, " + before + ", |", "recent(&world, now, " + before + ", false, |")

    locales = {
        "en": ["Chat settings", "Conversation tools", "Fade time", "Seconds before closed-chat messages disappear. Set to 0 to hide them.", "Show IMs and group messages when chat is closed", "Choose how conversations look. You can switch styles during a conversation."],
        "fr": ["Réglages du chat", "Outils de conversation", "Délai de disparition", "Durée en secondes des messages quand le chat est fermé. Choisissez 0 pour les masquer.", "Afficher les messages privés et de groupe quand le chat est fermé", "Choisissez la présentation des conversations. Vous pouvez la changer pendant une discussion."],
        "ja": ["チャット設定", "会話ツール", "メッセージの表示時間", "チャットを閉じたときにメッセージを表示する秒数です。0 にすると非表示になります。", "チャットを閉じたときに IM とグループメッセージを表示する", "会話の表示形式を選びます。会話の途中でも切り替えられます。"],
    }
    keys = ["settings", "tools", "fade", "fade-help", "private-preview", "style-help"]
    for lang, values in locales.items():
        path = f"crates/aurora-i18n/locales/{lang}.ftl"
        write(path, read(path) + "\n" + "".join(f"twilight-chat-{key} = {value}\n" for key, value in zip(keys, values)))
