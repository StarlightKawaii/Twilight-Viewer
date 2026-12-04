"""Show first-person controls at login and give actionable dialogs a central home."""


def apply(root, read, write, edit):
    src = "crates/aurora-viewer/src/"
    def change(path, old, new):
        edit(src + path, old, new)

    change("ui/login.rs", '                ui.label(RichText::new(client_tagline()).size(13.0).color(p.violet_pale));', '''                ui.label(RichText::new(client_tagline()).size(13.0).color(p.violet_pale));
                first_person_tips(ui, settings);''')
    change("ui/login/carousel.rs", "                        ui.add_space(8.0);\n                        if first_account {", """                        super::first_person_tips(ui, settings);
                        ui.add_space(8.0);
                        if first_account {""")
    change("ui/login.rs", '/// The Terms of Service page of Linden Lab', '''fn first_person_tips(ui: &mut egui::Ui, settings: &crate::settings::Settings) {
    if !settings.twilight_mmo_interface { return; }
    let keys = settings.keybinds.get(crate::keybinds::Action::Inventory);
    let inventory = keys.iter().flatten().min_by_key(|binding| binding.label().len()).map(|binding| binding.label());
    let pointer = if cfg!(target_os = "macos") { "Option (Alt)" } else { "Alt" };
    let tip = match inventory {
        Some(key) => aurora_i18n::tr!("twilight-first-person-tip", key = key, pointer = pointer),
        None => aurora_i18n::tr!("twilight-first-person-tip-no-key", pointer = pointer),
    };
    ui.add_space(4.0);
    ui.add(egui::Label::new(egui::RichText::new(tip).size(13.0)).wrap());
}

/// The Terms of Service page of Linden Lab''')
    change("ui/notifications.rs", "    pub open: bool,", """    pub open: bool,
    /// ID of the prompt taking the pointer in Twilight first person.
    pub first_person_dialog: Option<u64>,""")
    change("ui/notifications.rs", "/// List under the bell and toasts; returns the answers to apply.", '''/// Only invitations, offers and script questions need a reply in the world view.
fn first_person_question(n: &Notification, dnd: bool) -> bool {
    if n.quiet || n.transient || (dnd && !super::notification_center::dnd_shows(n)) { return false; }
    n.stays_until_answered() || (!n.read && n.interactive() && !matches!(
        n.data, Data::RegionRestart | Data::Update { .. } | Data::Complexity { .. }
    ))
}

/// The oldest waiting prompt stays in place when another arrives. Drawing the
/// original card preserves script button indexes, textbox drafts and consent.
pub(crate) fn first_person_prompt(
    ctx: &egui::Context, p: &Palette, icons: &Icons, world: &World,
    list: &mut Notifications, nui: &mut NotifUi, images: &HashMap<Uuid, egui::TextureHandle>,
    enabled: bool, dnd: bool,
) -> Option<(u64, Response)> {
    let id = (enabled && !nui.open && list.started).then(|| {
        list.list.iter().filter(|n| !nui.hidden.contains(&n.id) && first_person_question(n, dnd))
            .map(|n| n.id).min()
    }).flatten();
    nui.first_person_dialog = id;
    let id = id?;
    let n = list.list.iter_mut().find(|n| n.id == id)?;
    let room = ctx.content_rect().size();
    let out = egui::Area::new(egui::Id::new(("twilight-first-person-dialog", id)))
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .order(egui::Order::Foreground).movable(false).fade_in(false)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_width((room.x - 32.0).clamp(1.0, 350.0));
                egui::ScrollArea::vertical().max_height((room.y - 48.0).max(40.0)).show(ui, |ui| {
                    let answer = if close_script_prompt(ctx, n, true) { Some(Response::Dismiss) }
                        else { card(ui, p, icons, world, images, &mut nui.wanted_images, n, false, false) };
                    if ui.small_button(aurora_i18n::tr!("twilight-first-person-later")).clicked() {
                        // Retain the card and any typed draft in the notification list.
                        n.quiet = true;
                        return None;
                    }
                    answer
                }).inner
            }).inner
        }).inner;
    if n.quiet || out.is_some() { nui.first_person_dialog = None; }
    out.map(|response| (id, response))
}

/// List under the bell and toasts; returns the answers to apply.''')
    change("app.rs", "                let toasts_hidden = self.camera.mouselook() || self.photo_full_frame();", """                let first_person_prompts = self.settings.twilight_mmo_interface && self.camera.mouselook()
                    && !vr_active && !self.photo_full_frame() && !self.interface.hidden && !self.exit_prompt.open;
                let toasts_hidden = self.camera.mouselook() || self.photo_full_frame();""")
    change("app.rs", "                self.world.notifications = list;\n                self.world.notification_history = hist;", """                if let Some(answer) = ui::notifications::first_person_prompt(
                    &ctx, &p, &self.skin.icons, &self.world, &mut list, &mut self.notif_ui, toast_env.images,
                    first_person_prompts, dnd,
                ) { answers.push(answer); }
                self.world.notifications = list;
                self.world.notification_history = hist;""")
    change("app/twilight.rs", "            || self.media.focus.is_some() || self.web_has_focus()", """            || self.notif_ui.open || (self.camera.mouselook() && self.notif_ui.first_person_dialog.is_some())
            || self.media.focus.is_some() || self.web_has_focus()""")

    for lang, values in {
        "en": ("First person: { $key } opens Inventory. Hold { $pointer } to move the pointer. Dialogs appear in the center. Find them later under the notification bell.",
               "First person: Hold { $pointer } to move the pointer. Dialogs appear in the center. Find them later under the notification bell.", "Later · keep in notifications"),
        "fr": ("Vue subjective : { $key } ouvre l’inventaire. Maintenez { $pointer } pour libérer le pointeur. Les dialogues apparaissent au centre et restent accessibles sous la cloche.",
               "Vue subjective : maintenez { $pointer } pour libérer le pointeur. Les dialogues apparaissent au centre et restent accessibles sous la cloche.", "Plus tard · garder sous la cloche"),
        "ja": ("一人称視点では { $key } で持ち物を開き、{ $pointer } を押したままポインターを動かせます。ダイアログは中央に表示され、通知ベルから後で確認できます。",
               "一人称視点では { $pointer } を押したままポインターを動かせます。ダイアログは中央に表示され、通知ベルから後で確認できます。", "後で · 通知に残す"),
    }.items():
        path = f"crates/aurora-i18n/locales/{lang}.ftl"
        keys = ("tip", "tip-no-key", "later")
        write(path, read(path) + "".join(f"twilight-first-person-{key} = {value}\n" for key, value in zip(keys, values)))
