"""Twilight's own desktop skin, gentle steps and favorite map places."""
import re


def apply(root, read, write, edit):
    base = "crates/aurora-viewer/src/"
    app, settings = base + "app.rs", base + "settings.rs"
    theme = base + "theme.rs"
    colors = dict(violet="#82708F", indigo="#63546E", teal="#B1CABC", navy="#15131A",
                  panel="#28232D", bar="#201C25", field="#18161D", raised="#3C3443",
                  violet_light="#C4B5D1", violet_pale="#D9CCE2", ink="#EEE9F0",
                  muted="#BEB5C5", muted_dim="#968B9F", amber="#E7CC92", rose="#D5B3C7",
                  danger="#EE999D", success="#ADD2B6", warn="#E9BE91", danger_dim="#A2636A",
                  indigo_light="#AAB9DF", on_accent="#FFFFFF")
    text = read(theme)
    for field, value in colors.items():
        text, n = re.subn(r'(            ' + field + r': ")#[A-Fa-f0-9]+("\.into\(\),)',
                          lambda m: m[1] + value + m[2], text, count=1)
        if n != 1:
            raise ValueError("Missing theme role " + field)
    write(theme, text)
    edit(theme, "            panel_alpha: 230,", "            panel_alpha: 245,")
    edit(theme, "            button_radius: 5,", "            button_radius: 2,")
    edit(theme, "style.spacing.button_padding = egui::vec2(10.0, 5.0);", "style.spacing.button_padding = egui::vec2(8.0, 4.0);")
    edit(app, 'Skin::load(&egui_ctx, "aurora", text_scale(&settings))', 'Skin::load(&egui_ctx, "twilight", text_scale(&settings))')
    edit(base + "ui/skin.rs", 'skin_dirs("aurora")', 'skin_dirs("twilight")')
    classic = ["classic_bars", "classic_profiles", "classic_pay_window", "legacy_money_tracker",
               "classic_people", "classic_controls", "classic_about_land", "classic_search",
               "classic_region_estate", "classic_inventory", "classic_places"]
    for field in classic:
        edit(settings, f"            {field}: false,", f"            {field}: true,")
    edit(settings, "            world_map_style: WorldMapStyle::Aurora,", "            world_map_style: WorldMapStyle::Legacy,")
    migration = """        if s.twilight_profile_version < 5 {
            s.twilight_profile_version = 5;
            s.world_map_style = WorldMapStyle::Legacy;
""" + "".join(f"            s.{field} = true;\n" for field in classic) + "        }\n"
    text = read(settings)
    at = text.index("\n        s\n", text.index("if s.twilight_profile_version < 4"))
    write(settings, text[:at] + "\n" + migration.rstrip("\n") + text[at:])
    edit(settings, "    pub twilight_first_person: bool,", "    pub twilight_first_person: bool,\n    /// Use native short ground steps; Shift still runs normally.\n    pub twilight_small_steps: bool,")
    edit(settings, "            twilight_first_person: true,", "            twilight_first_person: true,\n            twilight_small_steps: true,")
    # Straight tab edges and a quiet lavender selection underline.
    pills = base + "ui/widgets/pills.rs"
    edit(pills, "        ui.painter().rect_filled(rect, radius, p.raised);", """        ui.painter().rect_filled(rect, radius, p.raised);
        ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], egui::Stroke::new(2.0, p.violet_light));""")
    edit(app, "        i.nudge_lr &= self.joystick.motion.axes[1] == 0.0;", """        i.nudge_lr &= self.joystick.motion.axes[1] == 0.0;
        // Request the simulator's short-step controls. Do not change local
        // positions, animation time or flight physics to fake a speed cap.
        if self.settings.twilight_small_steps && !self.running()
            && !self.world.agent.flying && !self.world.agent.is_sitting()
            && !i.up && !i.down && self.autopilot.is_none() {
            i.nudge_fb = i.forward || i.back;
            i.nudge_lr = i.strafe_left || i.strafe_right;
        }""")
    edit(app, "                self.show_twilight_scripts(&ctx, &p);", "                self.show_twilight_scripts(&ctx, &p);\n                self.show_twilight_pace(&ctx, &p);")

    # Favorite landmarks and inventory links retain their original permissions.
    ov = base + "ui/worldmap/overlay.rs"
    edit(ov, "    pub name: &'a str,", "    pub name: &'a str,\n    pub favorite: bool,")
    edit(ov, "struct Lm {", "struct Lm {\n    favorite: bool,")
    edit(ov, "            if it.asset_type != ASSET_LANDMARK || it.asset_id.is_nil() {", "            if crate::world::landmarks::inventory_item(inv, it.id).is_none_or(|i| i.asset_id.is_nil()) {")
    edit(ov, "                asset: i.asset_id,", "                asset: crate::world::landmarks::inventory_item(inv, i.id).expect(\"resolved above\").asset_id,\n                favorite: inv.in_folder_type(i.id, FOLDER_FAVORITES),")
    edit(ov, "    fn pins<'a>(&'a self, landmarks: &mut Landmarks) -> Vec<Pin<'a>> {", """    fn pins<'a>(&'a self, landmarks: &mut Landmarks) -> Vec<Pin<'a>> {
        self.pins_filtered(landmarks, false)
    }

    fn pins_filtered<'a>(&'a self, landmarks: &mut Landmarks, favorites_only: bool) -> Vec<Pin<'a>> {""")
    edit(ov, "            .filter_map(|(index, l)| match landmarks.resolve(l.asset) {", "            .filter(|(_, l)| !favorites_only || l.favorite)\n            .filter_map(|(index, l)| match landmarks.resolve(l.asset) {")
    edit(ov, "                    name: &l.name,", "                    name: &l.name,\n                    favorite: l.favorite,")
    edit(ov, "pub(super) enum Drawer {", "pub(super) enum Drawer {\n    Favorites,")
    edit(ov, '            "history" | "historique" => Drawer::History,', '            "favorites" => Drawer::Favorites,\n            "history" | "historique" => Drawer::History,')
    edit(ov, "                list.pins(&mut world.landmarks)", "                list.pins_filtered(&mut world.landmarks, self.ov.drawer != Some(Drawer::Landmarks))")
    edit(ov, "                && opts.world_double_click_tp\n                && let Some(l)", "                && opts.world_double_click_tp\n                && world.rlva_landmark_button_enabled()\n                && let Some(l)")
    edit(ov, "        let faces = [\n            (\n                Drawer::Landmarks,", """        let faces = [
            (Drawer::Favorites, "star-filled", p.amber, aurora_i18n::tr!("common-favorites"), None),
            (
                Drawer::Landmarks,""")
    start = "        let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), PILL_H), Sense::hover());\n        let mut x = row.left();\n        for (t, icon_name, tint, label, n) in faces {"
    edit(ov, start, "        ui.horizontal_wrapped(|ui| {\n        for (t, icon_name, tint, label, n) in faces {")
    edit(ov, "            let r = Rect::from_min_size(pos2(x, row.top()), Vec2::new(w, PILL_H));", "            let (r, _) = ui.allocate_exact_size(Vec2::new(w, PILL_H), Sense::hover());")
    edit(ov, "            x += w + 5.0;\n        }\n        ui.add_space(6.0);", "        }\n        });\n        ui.add_space(6.0);")
    edit(ov, "        match tab {\n            Drawer::Landmarks => {", """        match tab {
            Drawer::Favorites => {
                rows.extend(self.ov.landmarks.items.iter().enumerate()
                    .filter(|(_, l)| l.favorite && l.lower.contains(filter)).map(|(i, _)| Row::Landmark(i)));
                if rows.is_empty() {
                    rows.push(Row::Note(aurora_i18n::tr!("twilight-map-favorites-empty").into()));
                }
            }
            Drawer::Landmarks => {""")
    write(ov, read(ov) + "\n" + (root / "overlay/map_favorites.rs").read_text())
    wm = base + "ui/worldmap/mod.rs"
    edit(wm, "            self.focus_search = !std::mem::take(&mut self.opened_by_script);", "            self.focus_search = !std::mem::take(&mut self.opened_by_script);\n            if self.focus_search { self.ov.demo_drawer(\"favorites\"); }")
    edit(wm, "self.map(ui, p, world, tiles, cam, opts, map_size, None);", "self.twilight_favorite_map(ui, p, world, tiles, cam, opts, map_size, &mut actions);")
    edit(wm, "        let level = scale_to_level(256.0 * self.zoom.exp2());\n        heading(ui,", "        self.twilight_favorites_side(ui, p, world, cam);\n        let level = scale_to_level(256.0 * self.zoom.exp2());\n        heading(ui,")
    edit(wm, "draw_pin(&painter, p, sp)", "draw_pin(&painter, p, sp, pin.favorite)")
    edit(wm, "fn draw_pin(painter: &egui::Painter, p: &Palette, at: Pos2) -> Pos2 {", "fn draw_pin(painter: &egui::Painter, p: &Palette, at: Pos2, favorite: bool) -> Pos2 {")
    edit(wm, '    let center = at - vec2(0.0, size * 0.45);\n    if let Some(t) = super::icons::global("map-pin-filled") {', '    let center = at - vec2(0.0, size * 0.45);\n    if let Some(t) = super::icons::global(if favorite { "star-filled" } else { "map-pin-filled" }) {')
    edit(wm, "Vec2::splat(size)), uv, p.rose);", "Vec2::splat(size)), uv, if favorite { p.amber } else { p.rose });")

    audio = "crates/aurora-audio/src/mixer.rs"
    edit(audio, "use std::sync::Arc;", 'use std::sync::Arc;\n#[path = "twilight_fades.rs"]\nmod twilight_fades;')
    write("crates/aurora-audio/src/twilight_fades.rs", (root / "overlay/audio_fades.rs").read_text())
    edit(audio, "            gain: g,\n            target: g,", "            gain: if looped && channel == Channel::Ambient { (0.0, 0.0) } else { g },\n            target: g,")
    edit(audio, "            self.binaural_gain = g;", "            self.binaural_gain = if self.fresh && self.ambient_fades() { 0.0 } else { g };")
    edit(audio, "impl WorldVoice {", """impl WorldVoice {
    fn ambient_fades(&self) -> bool { self.looped && Some(self.bus) == Channel::Ambient.bus() }
""")
    edit(audio, "        let target = if self.stopping { (0.0, 0.0) } else { self.target };", """        let wanted = if self.stopping { (0.0, 0.0) } else { self.target };
        let target = (
            twilight_fades::target(self.gain.0, wanted.0, frames, self.ambient_fades(), self.stopping),
            twilight_fades::target(self.gain.1, wanted.1, frames, self.ambient_fades(), self.stopping));""")
    edit(audio, "        !self.stopping && (self.looped || self.pos + 1 < len)", """        let tail = self.ambient_fades() && (self.gain.0.max(self.gain.1) > 0.0001 || (self.blend > 0.0 && self.binaural_gain > 0.0001));
        (!self.stopping || tail) && (self.looped || self.pos + 1 < len)""")
    edit(audio, "        let target = if self.stopping { 0.0 } else { self.binaural_target };", """        let wanted = if self.stopping { 0.0 } else { self.binaural_target };
        let target = twilight_fades::target(self.binaural_gain, wanted, frames, self.ambient_fades(), self.stopping);""")
    edit(settings, "            s.twilight_profile_version = 5;", "            s.twilight_profile_version = 5;\n            s.audio.sound_reverb = false;")

    edit(settings, "    pub twilight_small_steps: bool,", "    pub twilight_small_steps: bool,\n    /// Viewer-local acoustic hints only, keyed by the exact prim UUID.\n    pub twilight_acoustic_materials: std::collections::HashMap<uuid::Uuid, u8>,")
    edit(settings, "            twilight_small_steps: true,", "            twilight_small_steps: true,\n            twilight_acoustic_materials: Default::default(),")
    main = base + "main.rs"
    edit(main, "mod mac_resources;", "mod mac_resources;\nmod twilight_acoustics;")
    write(base + "twilight_acoustics.rs", (root / "overlay/acoustics.rs").read_text())
    scene = base + "scene/mod.rs"
    edit(scene, "    twilight_mist_enabled: bool,", "    twilight_mist_enabled: bool,\n    twilight_acoustic_materials: std::collections::HashMap<Uuid, u8>,")
    edit(scene, "            twilight_mist_enabled: false,", "            twilight_mist_enabled: false,\n            twilight_acoustic_materials: Default::default(),")
    edit(app, "        self.scene\n            .update_sound_reverb", "        self.scene.set_twilight_acoustics(&self.settings.twilight_acoustic_materials);\n        self.scene\n            .update_sound_reverb")
    rev = base + "scene/sound_reverb.rs"
    edit(rev, "struct Reflector {", "struct Reflector {\n    reflectivity: f32,")
    edit(rev, "                Some(Reflector {\n                    surface:", "                Some(Reflector {\n                    reflectivity: crate::twilight_acoustics::reflectivity(*self.twilight_acoustic_materials.get(&world.objects.get(idx)?.full_id).unwrap_or(&0)),\n                    surface:")
    # Existing geometry fixtures explicitly opt into reflection.
    edit(rev, "        Reflector {\n            surface:", "        Reflector {\n            reflectivity: 1.0,\n            surface:")
    edit(rev, "let _ = tx.send((Estimate::of(&hits), sky, started.elapsed()));", "let _ = tx.send((twilight_reflection_estimate(&request), sky, started.elapsed()));")
    edit(rev, "level: t * t * (3.0 - 2.0 * t),", "level: 0.18 * t * t * (3.0 - 2.0 * t),")
    edit(rev, "decay: (SABINE * path / absorption).clamp(ReverbParams::MIN_DECAY, ReverbParams::MAX_DECAY),", "decay: (SABINE * path / absorption).clamp(ReverbParams::MIN_DECAY, 0.8),")
    write(rev, read(rev) + "\n" + (root / "overlay/reflection_estimate.rs").read_text())
