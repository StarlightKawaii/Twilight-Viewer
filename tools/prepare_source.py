#!/usr/bin/env python3
"""Apply reviewed Twilight changes to the exact upstream revision.

A fresh checkout resolves the pinned GPU dependency before applying the viewer
patches. An already prepared archive is verified offline.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def locale_files(source: Path) -> list[Path]:
    return sorted(path for path in (source / "crates/aurora-i18n/locales").glob("*.ftl")
                  if path.is_file() and not path.name.startswith("._"))


def once(text: str, before: str, after: str, path: str) -> str:
    count = text.count(before)
    if count != 1:
        raise ValueError(f"{path}: expected one patch anchor, found {count}: {before[:70]!r}")
    return text.replace(before, after, 1)


def prepare(source: Path, verify_git: bool = True, cargo_home: Path | None = None) -> dict[str, str]:
    source = source.resolve(strict=True)
    lock = json.loads((ROOT / "upstream.lock.json").read_text())
    marker = source / ".twilight-patched.json"
    if marker.exists():
        manifest = json.loads(marker.read_text())
        if manifest["patch_sha256"] != patch_digest():
            raise ValueError("Twilight changes differ from the prepared source. Use a fresh upstream checkout.")
        for path, expected in manifest["files"].items():
            if digest((source / path).read_bytes()) != expected:
                raise ValueError(f"Prepared file changed: {path}. Use a fresh checkout; nothing overwritten.")
        return manifest["files"]
    if verify_git:
        actual = subprocess.check_output(["git", "-C", str(source), "rev-parse", "HEAD"], text=True).strip()
        if actual != lock["commit"]:
            raise ValueError(f"Wrong upstream revision: expected {lock['commit']}, got {actual}")
        subprocess.run(["git", "-C", str(source), "diff", "--exit-code", "--quiet"], check=True)

    # The Windows recipe extends the workspace exclusions created by vendoring.
    # Check the original Git revision first, then prepare its GPU dependency.
    from vendor_wgpu import vendor
    vendor(source, cargo_home or Path(os.environ.get("CARGO_HOME", ROOT / ".tools/cargo")))

    changes: dict[str, bytes] = {}

    def read(path: str) -> str:
        data = changes[path] if path in changes else (source / path).read_bytes()
        return data.decode("utf-8-sig")

    def write(path: str, text: str) -> None:
        changes[path] = text.encode("utf-8")

    def edit(path: str, before: str, after: str) -> None:
        write(path, once(read(path), before, after, path))

    app = "crates/aurora-viewer/src/app.rs"
    settings = "crates/aurora-viewer/src/settings.rs"
    keys = "crates/aurora-viewer/src/keybinds.rs"
    edit(app, "mod gaming_mode;", "mod gaming_mode;\nmod twilight;")
    edit(app, "mod twilight;", "mod twilight;\nmod twilight_scripts;")
    edit(app, "    gaming_mode: gaming_mode::GamingMode,", "    gaming_mode: gaming_mode::GamingMode,\n    twilight_input: twilight::TwilightInput,")
    edit(app, "    twilight_input: twilight::TwilightInput,", "    twilight_input: twilight::TwilightInput,\n    twilight_scripts: twilight_scripts::BulkScripts,")
    edit(app, "            gaming_mode: Default::default(),", "            gaming_mode: Default::default(),\n            twilight_input: Default::default(),")
    edit(app, "            twilight_input: Default::default(),", "            twilight_input: Default::default(),\n            twilight_scripts: Default::default(),")
    edit(app, "        self.mouselook_alt_cursor();", "        self.twilight_frame();\n        self.mouselook_alt_cursor();")
    edit(app, "        self.twilight_frame();", "        self.twilight_frame();\n        self.twilight_scripts_frame();")
    edit(app, "                self.show_script_recovery(&ctx, &p);", "                self.show_script_recovery(&ctx, &p);\n                self.show_twilight_scripts(&ctx, &p);")
    edit(app, "        if let NetEvent::InventoryContentSaved { request, item, result } = ev {", "        if let NetEvent::InventoryContentSaved { request, item, result } = ev {\n            if self.twilight_script_saved(request, &result) {\n                return;\n            }")
    edit(app, "            Action::Mouselook => self.toggle_mouselook(),", "            Action::Mouselook => self.twilight_toggle_view(),\n            Action::TwilightBuild => self.twilight_toggle_build(),")
    edit(app, "            Action::PhotoWindow => self.photo_window_shortcut(),", "            Action::PhotoWindow => self.twilight_photo(),")
    write("crates/aurora-viewer/src/app/twilight.rs", (ROOT / "overlay/twilight.rs").read_text())
    write("crates/aurora-viewer/src/app/twilight_state.rs", (ROOT / "overlay/twilight_state.rs").read_text())
    write("crates/aurora-viewer/src/app/twilight_scripts.rs", (ROOT / "overlay/twilight_scripts.rs").read_text())
    write("crates/aurora-viewer/src/app/script_files.rs", (ROOT / "overlay/script_files.rs").read_text())
    edit("crates/aurora-viewer/src/imports/mod.rs", "mod file_picker;", "pub(crate) mod file_picker;")
    picker = "crates/aurora-viewer/src/imports/file_picker.rs"
    edit(picker, "pub(super) enum Kind {", "pub(crate) enum Kind {")
    edit(picker, "pub(super) struct Cancellation", "pub(crate) struct Cancellation")
    write("crates/aurora-viewer/src/links.rs", (ROOT / "overlay/links.rs").read_text())

    login = "crates/aurora-viewer/src/ui/login.rs"
    edit(login, "mod chrome;", "mod chrome;\nmod twilight_background;")
    edit(login, "pub fn draw_background(ui: &egui::Ui, p: &Palette) {", "pub fn draw_background(ui: &egui::Ui, p: &Palette) {\n    if twilight_background::paint(ui) {\n        return;\n    }")
    write("crates/aurora-viewer/src/ui/login/twilight_background.rs", (ROOT / "overlay/twilight_background.rs").read_text())
    for lang in ("en", "fr"):
        write(f"news/{lang}.md", (ROOT / f"overlay/news-{lang}.md").read_text())
    edit(login, 'aurora_i18n::tr!("ui-login-second-life-client-rust-metal")', 'aurora_i18n::tr!("twilight-login-tagline")')
    edit(login, 'aurora_i18n::tr!("ui-login-second-life-client-rust-vulkan")', 'aurora_i18n::tr!("twilight-login-tagline")')

    inventory_view = "crates/aurora-viewer/src/ui/inventory/view.rs"
    edit(inventory_view, "            separate_searches: false,", "            separate_searches: true,")
    if "show_favorites: true" not in read(inventory_view):
        raise ValueError("The Favorites tab must remain visible by default")
    inventory = "crates/aurora-viewer/src/ui/inventory.rs"
    edit(inventory, "pub struct InventoryUi {", "pub struct InventoryUi {\n    pub twilight_bulk_scripts: bool,\n    pub twilight_asset_workspace: bool,")
    edit(inventory, "    floater.show(ctx, p, open, |ui| {\n        if let Some(dual) = dual.as_deref_mut() {", '''    floater.show(ctx, p, open, |ui| {
        ui.horizontal_wrapped(|ui| {
            if super::widgets::action_button(ui, p, "file-import", aurora_i18n::tr!("twilight-script-title"), super::widgets::ActionKind::Flat, Vec2::new(0.0, 28.0)).clicked() {
                st.twilight_bulk_scripts = true;
            }
            if super::widgets::action_button(ui, p, "cube-3d-sphere", aurora_i18n::tr!("twilight-asset-workspace"), super::widgets::ActionKind::Flat, Vec2::new(0.0, 28.0)).clicked() {
                st.twilight_asset_workspace = true;
            }
        });
        if let Some(dual) = dual.as_deref_mut() {''')

    edit(settings, "pub struct Settings {", "pub struct Settings {\n    /// Twilight: enter ordinary mouse-look once after login; local only.\n    pub twilight_first_person: bool,")
    edit(settings, "        Settings {\n            update_mode:", "        Settings {\n            twilight_first_person: true,\n            update_mode:")
    edit(settings, "    pub twilight_first_person: bool,", "    pub twilight_first_person: bool,\n    pub twilight_fae_mist: bool,\n    pub twilight_mist_strength: f32,")
    edit(settings, "            twilight_first_person: true,", "            twilight_first_person: true,\n            twilight_fae_mist: true,\n            twilight_mist_strength: 0.55,")
    edit(settings, "            keybinds: Default::default(),", "            keybinds: crate::keybinds::KeyBindings::twilight(),")
    edit(keys, "    Mouselook,\n    ResetCamera,", "    Mouselook,\n    /// Twilight: toggle the existing building tools and release the pointer.\n    TwilightBuild,\n    ResetCamera,")
    edit(keys, "                    (Action::Mouselook, aurora_i18n::tr!(\"common-mouselook\")),", "                    (Action::Mouselook, aurora_i18n::tr!(\"common-mouselook\")),\n                    (Action::TwilightBuild, aurora_i18n::tr!(\"twilight-build-mode\")),")
    edit(keys, "            (Action::Mouselook, [k(K::KeyM), None]),", "            (Action::Mouselook, [k(K::KeyM), None]),\n            (Action::TwilightBuild, [k(K::KeyB), None]),")
    insertion = '''impl KeyBindings {
    /// A new Twilight profile. The upstream defaults stay available to tests
    /// and migration logic; the ordinary preferences still rebind each key.
    pub fn twilight() -> Self {
        let mut keys = Self::default();
        keys.set(Action::PhotoWindow, 1, k(KeyCode::KeyP));
        keys.set(Action::StopMoving, 0, None);
        keys.set(Action::Up, 0, k(KeyCode::Space));
        keys.set(Action::Up, 1, k(KeyCode::PageUp));
        keys.set(Action::Down, 0, k(KeyCode::KeyC));
        keys.set(Action::Down, 1, k(KeyCode::PageDown));
        keys
    }

'''
    # There are two impl blocks; select the one containing the layout table.
    edit(keys, "impl KeyBindings {\n    /// The defaults for a keyboard layout.", insertion + "    /// The defaults for a keyboard layout.")

    # MMO profile: preserve the existing SL message routing, permissions and
    # eye-midpoint camera. Only the local shell and bindings change.
    edit(settings, "    pub twilight_first_person: bool,", "    pub twilight_first_person: bool,\n    pub twilight_mmo_interface: bool,\n    pub twilight_profile_version: u32,")
    edit(settings, "            twilight_first_person: true,", "            twilight_first_person: true,\n            twilight_mmo_interface: true,\n            twilight_profile_version: 0,")
    edit(settings, "            chat_bar: ChatBar::Always,\n            former_autohide_chat_bar: None,", "            chat_bar: ChatBar::ConversationsOnly,\n            former_autohide_chat_bar: None,")
    # Overhead bubbles remain an opt-in; the MMO default is the corner feed.
    edit(settings, "            chat_bubble_opacity: 0.5,", "            chat_bubble_opacity: 0.45,")
    edit(app, "    fn chat_bubbles(&self) -> bool {", """    fn chat_bubbles(&self) -> bool {
        // Nearby speech only; private IM/group sessions never enter BubbleChat.
        if self.settings.twilight_mmo_interface && (self.panels.chat || self.twilight_input.chat_requested) { return false; }""")
    bubbles = "crates/aurora-viewer/src/ui/chat_bubbles.rs"
    edit(bubbles, "    let alpha = distance_alpha(distance);\n    if alpha <= 0.0 {", "    let mut alpha = distance_alpha(distance);\n    if alpha <= 0.0 {")
    edit(bubbles, "    let lines: Vec<_> = frame.chat.lines(&id, frame.now).collect();", """    let lines: Vec<_> = frame.chat.lines(&id, frame.now).collect();
    // Fade the final three seconds, preserving the normal lifetime and text.
    if !typing && let Some((latest, _)) = lines.last() {
        let remaining = crate::world::bubble_chat::LINE_SECONDS
            - frame.now.saturating_duration_since(latest.said).as_secs_f32();
        alpha *= (remaining / 3.0).clamp(0.0, 1.0);
    }""")
    edit(settings, "            conversations_opacity: 1.0,", "            conversations_opacity: 0.62,")
    edit(settings, "        s.new_profile = new_profile;\n        s.finished(newer)", """        s.new_profile = new_profile;
        let mut s = s.finished(newer);
        if s.twilight_profile_version < 3 {
            s.twilight_profile_version = 3;
            s.chat_bubbles = true;
            s.chat_bubble_opacity = 0.45;
            s.camera.mouselook_follow_eyes = true;
            s.camera.show_interface_in_mouselook = true;
            s.show_minimap = true;
            s.chat_bar = ChatBar::ConversationsOnly;
            s.conversations_opacity = 0.62;
            s.conversations_active_opacity_override = false;
            s.conversations_own_windows = false;
            use crate::keybinds::Action;
            let defaults = crate::keybinds::KeyBindings::twilight();
            for action in [Action::Mouselook, Action::WorldMap, Action::Inventory] {
                for (slot, binding) in defaults.get(action).into_iter().enumerate() {
                    s.keybinds.set(action, slot, binding);
                }
            }
        }
        if s.twilight_profile_version < 4 {
            s.twilight_profile_version = 4;
            s.automatic_fly = false;
            s.chat_bubbles = false;
            s.console_opacity = 0.45;
            use crate::keybinds::Action;
            let defaults = crate::keybinds::KeyBindings::twilight();
            for action in [Action::Up, Action::Down, Action::Mouselook] {
                for (slot, binding) in defaults.get(action).into_iter().enumerate() {
                    s.keybinds.set(action, slot, binding);
                }
            }
        }
        s""")
    edit(settings, "            automatic_fly: true,", "            automatic_fly: false,")
    edit(settings, "            console_opacity: crate::ui::surface_opacity::CONSOLE,", "            console_opacity: 0.45,")
    # Also applies to a first-run/offline default, before loading any account.
    edit("crates/aurora-viewer/src/camera/settings.rs", "            mouselook_follow_eyes: false,", "            mouselook_follow_eyes: true,")
    edit("crates/aurora-viewer/src/camera/settings.rs", "            show_interface_in_mouselook: false,", "            show_interface_in_mouselook: true,")
    edit(keys, "        keys.set(Action::PhotoWindow, 1, k(KeyCode::KeyP));", """        keys.set(Action::PhotoWindow, 1, k(KeyCode::KeyP));
        keys.set(Action::Mouselook, 0, k(KeyCode::KeyV));
        keys.set(Action::WorldMap, 1, k(KeyCode::KeyM));
        keys.set(Action::Inventory, 1, k(KeyCode::KeyI));""")
    # A held Shift uses the normal SL temporary-run state and permission
    # checks. It never changes the saved Always Run preference or speed.
    edit(app, "    fn update_move_input(&mut self, typing: bool, dt: f32) {", "    fn update_move_input(&mut self, typing: bool, dt: f32) {\n        self.twilight_shift_run(typing);")
    edit(app, "let temp_run = (self.temp_run.is_some() || self.joystick.running || self.game_control.running)", "let temp_run = (self.temp_run.is_some() || self.twilight_input.shift_run || self.joystick.running || self.game_control.running)")
    edit("crates/aurora-viewer/src/app/own_motion.rs", "self.temp_run.is_some() || self.autopilot.as_ref().is_some_and(|a| a.run)", "self.temp_run.is_some() || self.twilight_input.shift_run || self.autopilot.as_ref().is_some_and(|a| a.run)")
    edit(app, "        if let NetCommand::SetAlwaysRun(run) = &mut cmd {", """        if let NetCommand::SetAlwaysRun(run) = &mut cmd {
            *run |= self.twilight_input.shift_run && !self.world.rlva.has("temprun");""")
    edit(app, "                self.shift = false;\n                self.right_drag = false;", "                self.shift = false;\n                self.twilight_clear_shift_run();\n                self.right_drag = false;")
    # A/D strafe in both MMO views, including while Shift is held.
    text = read(app)
    old = "self.shift != self.settings.arrows_strafe"
    if text.count(old) != 3: raise ValueError("Movement strafe sites changed")
    write(app, text.replace(old, "(self.settings.twilight_mmo_interface || self.shift != self.settings.arrows_strafe)"))
    hold = "crates/aurora-viewer/src/app/cursor_hold.rs"
    edit(hold, """        if kind == HoldKind::Mouselook {
            // LLToolGun::handleSelect: the hidden cursor waits at the centre,
            // not over the button that started mouselook
            self.move_cursor_to_center();
        }
        let Some(g) = &self.gfx else {""", """        let Some(g) = &self.gfx else {""")
    edit(hold, "        g.window.set_cursor_visible(false);", """        g.window.set_cursor_visible(false);
        if kind == HoldKind::Mouselook {
            // Lock first: centering an associated macOS cursor can otherwise
            // turn its old absolute position into a relative look jump.
            if self.settings.twilight_mmo_interface { self.twilight_input.pointer_transition(); }
            self.move_cursor_to_center();
        }""")
    edit(hold, "        let Some(back) = self.cursor_hold.give_back(focus_lost) else {\n            return;\n        };", """        let Some(back) = self.cursor_hold.give_back(focus_lost) else {
            return;
        };
        if self.settings.twilight_mmo_interface { self.twilight_input.pointer_transition(); }""")

    edit(app, "    fn start_chat(&mut self) {", "    fn start_chat(&mut self) {\n        if self.settings.twilight_mmo_interface { self.twilight_start_chat(); return; }")
    edit(app, "    fn on_input(&mut self, input: Input, pressed: bool) {", """    fn on_input(&mut self, input: Input, pressed: bool) {
        if pressed && input == Input::key(winit::keyboard::KeyCode::Escape)
            && !egui::Popup::is_any_open(&self.egui_ctx) && (self.twilight_close_chat() || self.twilight_escape_pointer()) { return; }""")
    for action, panel, identifier in [("Inventory", "inventory", "inventory"), ("WorldMap", "world_map", "worldmap")]:
        edit(app, f'            Action::{action} => ui::widgets::toggle_floater(&self.egui_ctx, "{identifier}", &mut self.panels.{panel}),', f'            Action::{action} => {{ self.twilight_panel_pointer(); ui::widgets::toggle_floater(&self.egui_ctx, "{identifier}", &mut self.panels.{panel}); }},')
    edit(app, "    fn camera_mouse_delta(&mut self, dx: f32, dy: f32) {", """    fn camera_mouse_delta(&mut self, dx: f32, dy: f32) {
        if self.settings.twilight_mmo_interface && self.camera.mouselook() && self.vr_camera.is_none() {
            let captured = self.cursor_hold.held() && self.focused;
            let free = self.twilight_pointer_free() || self.alt_cursor.free();
            if !self.twilight_input.accept_pointer_motion(captured, free) { return; }
        }""")
    edit("crates/aurora-viewer/src/app/cursor_hold.rs", "    pub(super) fn mouselook_capture_enabled(&self) -> bool {", "    pub(super) fn mouselook_capture_enabled(&self) -> bool {\n        if self.twilight_pointer_free() { return false; }")
    edit(app, "    fn mouselook_right_button(&mut self, pressed: bool, over_ui: bool) -> bool {", """    fn mouselook_right_button(&mut self, pressed: bool, over_ui: bool) -> bool {
        if self.settings.twilight_mmo_interface && self.camera.mouselook() && self.in_world() {
            if pressed && !over_ui && self.context_menu.is_none() {
                self.twilight_stop_held_movement();
                if !self.twilight_pointer_free() && let Some(g) = &self.gfx {
                    let size = g.window.inner_size();
                    self.cursor_pos = (size.width as f32 / 2.0, size.height as f32 / 2.0);
                }
                self.twilight_input.pointer_menu = true;
                self.set_mouselook_grab(false);
                self.open_context_menu();
                return true;
            }
            if !pressed && self.twilight_input.pointer_menu { self.right_drag = false; return true; }
        }""")
    edit(app, "                self.chat_ui.follow_bar_mode(&ctx, &mut self.panels.chat);", """                if self.settings.twilight_mmo_interface {
                    self.chat_ui.bar_mode = crate::settings::ChatBar::ConversationsOnly;
                    if !self.twilight_input.chat_requested { self.chat_ui.focus_request = false; }
                }
                self.chat_ui.follow_bar_mode(&ctx, &mut self.panels.chat);""")
    edit(app, "                open_conversations_for_focus(&ctx, &self.world, &self.chat_ui, &mut self.panels.chat);", """                open_conversations_for_focus(&ctx, &self.world, &self.chat_ui, &mut self.panels.chat);
                if self.settings.twilight_mmo_interface && !self.twilight_input.chat_requested { self.panels.chat = false; }
                self.chat_ui.twilight_mmo = self.settings.twilight_mmo_interface;""")
    edit(app, "                self.panels.chat = open;", """                self.panels.chat = open;
                if !open && self.settings.twilight_mmo_interface { self.twilight_input.chat_requested = false; }""")
    edit(app, """                if self.skin.layout.chat_toasts
                    && (crate::demo::chat_volume_comparison() || !ui::chat::nearby_chat_shown(&ctx, &self.chat_ui, self.panels.chat))""", """                if (self.settings.twilight_mmo_interface && !self.panels.chat && !self.twilight_input.chat_requested)
                    || (!self.settings.twilight_mmo_interface && self.skin.layout.chat_toasts
                        && (crate::demo::chat_volume_comparison() || !ui::chat::nearby_chat_shown(&ctx, &self.chat_ui, self.panels.chat)))""")
    edit(app, "                    let residents = !(self.chat_bubbles() && self.settings.chat_bubbles_hide_console);", """                    let residents = self.settings.twilight_mmo_interface
                        || !(self.chat_bubbles() && self.settings.chat_bubbles_hide_console);
                    if self.demo && self.frame_count == 750 && std::env::var_os("TWILIGHT_CORNER_CHAT_CHECK").is_some() {
                        let lines = self.world.chat.iter().rev().filter(|line| !line.blocked).take(5).count();
                        eprintln!("twilight-corner-chat visible=true lines={lines}");
                    }""")
    edit(app, "                        if crate::demo::chat_volume_comparison() {\n                            3600.0", """                        if self.settings.twilight_mmo_interface {
                            // Keep the latest few messages readable in a quiet
                            // scene; Enter opens the complete history and input.
                            f32::INFINITY
                        } else if crate::demo::chat_volume_comparison() {
                            3600.0""")
    edit(app, "                        self.settings.chat_console_max_lines,", "                        if self.settings.twilight_mmo_interface { self.settings.chat_console_max_lines.clamp(1, 5) } else { self.settings.chat_console_max_lines },")
    edit(app, "                        !(self.settings.classic_chat_lines || crate::demo::chat_lines_scenario() == Some(true)),", "                        self.settings.twilight_mmo_interface || !(self.settings.classic_chat_lines || crate::demo::chat_lines_scenario() == Some(true)),")
    chat = "crates/aurora-viewer/src/ui/chat.rs"
    edit(chat, "mod action_marker;", "mod action_marker;\nmod twilight;")
    edit(chat, "pub struct ChatUi {", "pub struct ChatUi {\n    pub twilight_mmo: bool,\n    twilight_mode: twilight::Mode,\n    twilight_last_selected: Option<uuid::Uuid>,")
    edit(chat, "    popout::show(ctx, env, world, st, &mut actions, open);", "    if !st.twilight_mmo || *open { popout::show(ctx, env, world, st, &mut actions, open); }")
    edit(chat, "    let enlarged = st.previews.enlarged();", """    if st.twilight_mmo && *open && !egui::Popup::is_any_open(ctx)
        && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
        *open = false;
        st.let_keyboard_go();
    }
    let enlarged = st.previews.enlarged();""")
    edit(chat, "    if st.contacts {\n        // the tear-off button", "    if st.twilight_mmo {\n        // MMO conversations stay in this tabbed panel.\n    } else if st.contacts {\n        // the tear-off button")
    edit(chat, "        if style.workspace() {\n            let env = workspace::Env {", """        if st.twilight_mmo {
            twilight::show(ui, p, icons, emoji, pics, gestures, world, st, &mut actions, &own_name);
            return bounds;
        }
        if style.workspace() {
            let env = workspace::Env {""")
    write("crates/aurora-viewer/src/ui/chat/twilight.rs", (ROOT / "overlay/twilight_chat.rs").read_text())
    main = "crates/aurora-viewer/src/main.rs"
    edit(main, "mod allocator;", "mod allocator;\nmod mac_resources;")
    edit(main, "fn main() -> anyhow::Result<()> {", "fn main() -> anyhow::Result<()> {\n    mac_resources::prepare();")
    edit("crates/aurora-viewer/src/ui/media_pack.rs", "pub fn card(ctx: &egui::Context, p: &Palette, icons: &Icons) -> Option<bool> {", """pub fn card(ctx: &egui::Context, p: &Palette, icons: &Icons) -> Option<bool> {
        // Offline automation declines the optional download in its demo profile.
        if std::env::var("AURORA_DEMO").as_deref() == Ok("1")
            && std::env::var_os("TWILIGHT_OFFLINE_TEST").is_some() { return Some(false); }""")
    write("crates/aurora-viewer/src/mac_resources.rs", (ROOT / "overlay/mac_resources.rs").read_text())

    # Notification preferences must not make a hidden MMO panel appear.
    edit(app, "                self.chat_ui.flash_unread = self.settings.flash_unread_conversations;", """                if self.settings.twilight_mmo_interface && !self.twilight_input.chat_requested { open = false; }
                self.chat_ui.flash_unread = self.settings.flash_unread_conversations;""")
    camera = "crates/aurora-viewer/src/ui/options/pages/camera.rs"
    edit(camera, '            cx.group(tr!("common-viewpoint"), |cx| {', '''            cx.group(tr!("common-viewpoint"), |cx| {
                cx.toggle(
                    tr!("twilight-first-person"),
                    tr!("twilight-first-person-help"),
                    &field!(twilight_first_person),
                );
                cx.toggle(tr!("twilight-mmo-interface"), tr!("twilight-mmo-interface-help"), &field!(twilight_mmo_interface));''')
    edit(camera, '            cx.group(tr!("common-camera-movement"), |cx| {', '''            cx.group(tr!("twilight-mist-title"), |cx| {
                cx.toggle(tr!("twilight-mist-enabled"), tr!("twilight-mist-help"), &field!(twilight_fae_mist));
                cx.slider(tr!("twilight-mist-strength"), tr!("twilight-mist-help"), &field!(twilight_mist_strength), 0.0..=1.0, "");
            });
            cx.group(tr!("common-camera-movement"), |cx| {''')

    # A transient per-face flag routes mist through the normal blended pool.
    # The source material fields are untouched, and face_mode recomputes the
    # real current pass when the effect ends, including concurrent alpha edits.
    scene = "crates/aurora-viewer/src/scene/mod.rs"
    edit(scene, "pub mod rez;", "pub mod rez;\nmod twilight_mist;")
    write("crates/aurora-viewer/src/scene/twilight_mist.rs", (ROOT / "overlay/scene_mist.rs").read_text())
    edit(scene, "pub struct Scene {", "pub struct Scene {\n    twilight_mist_enabled: bool,")
    edit(scene, "        Scene {\n            snow_detail:", "        Scene {\n            twilight_mist_enabled: false,\n            snow_detail:")
    edit(scene, "    pub rez_glow: bool,", "    pub rez_glow: bool,\n    pub rez_mist: bool,")
    for path in sorted((source / "crates/aurora-viewer/src").rglob("*.rs")):
        rel = path.relative_to(source).as_posix()
        text = read(rel)
        changed = re.sub(r"(?m)^(\s*)rez_glow: ([^,\n]+),", r"\1rez_glow: \2,\n\1rez_mist: false,", text)
        if changed != text:
            write(rel, changed)
    edit(scene, "    (pass, pool)\n}", "    if f.rez_mist && pass != Pass::Hidden && !f.water_exclusion() {\n        pass = Pass::Blend;\n    }\n    (pass, pool)\n}")
    rez = "crates/aurora-viewer/src/scene/rez.rs"
    before = "let (pass, pool) = face_mode(f, alpha, channel, object_auto_mask);"
    text = read(scene)
    if text.count(before) != 2:
        raise ValueError("Expected both fresh-face and texture-change classifiers")
    write(scene, text.replace(before, "f.rez_mist = twilight_mist::face_enabled(self.twilight_mist_enabled, &self.textures, renderer, f);\n            " + before))
    edit(scene, "        self.rez_first_texels(renderer, &changed);", "        self.rez_first_texels(renderer, &changed);\n        self.reclassify_slots(renderer, &changed);")
    edit(rez, "    for f in faces {\n        renderer.records.set_rez(f.record, value);", "    for f in faces {\n        let mist = value[1] & 0xff != rez_mode::NONE && value[1] & 0xff != rez_mode::GLINT;\n        changed |= f.rez_mist != mist;\n        f.rez_mist = mist;\n        renderer.records.set_rez(f.record, value);")
    edit(rez, "            if rez_faces(renderer, &mut g.faces, value, glow) {", '''            let mut changed = rez_faces(renderer, &mut g.faces, value, glow);
            for (fi, face) in g.faces.iter_mut().enumerate() {
                face.rez_mist = super::twilight_mist::face_enabled(self.twilight_mist_enabled, &self.textures, renderer, face);
                let (pass, pool) = super::face_mode(face, &self.textures.alpha_by_slot, &self.textures.alpha_channel_by_slot, !g.rigged && !g.hud);
                if face.pass != pass || face.glow_pool != pool {
                    face.pass = pass;
                    face.glow_pool = pool;
                    changed = true;
                    if let Some(mut record) = renderer.records.get(face.record).copied() {
                        record.flags[0] = (record.flags[0] & !(aurora_render::flags::ALPHA_BLEND | aurora_render::flags::ALPHA_MASK)) | face.record_flags();
                        if !g.rigged && !g.hud { record.set_layer_rank(super::stacked_layer_rank(pass, face.te_index)); }
                        renderer.records.set(face.record, record);
                    }
                    renderer.records.set_face(face.record, super::cull_face(face, m, fi == 0));
                    self.pick.changed(m);
                }
            }
            if changed {''')
    edit(rez, "face_fades: Vec<(u32, [u32; 4], Instant)>", "face_fades: Vec<(u32, [u32; 4], Instant, u32)>")
    edit(rez, "self.rez.face_fades.push((f.record, fade, now + FADE + SWEEP_TAIL));", "self.rez.face_fades.push((f.record, fade, now + FADE + SWEEP_TAIL, f.base_slot));")
    edit(rez, "        rez.face_fades.retain(|&(record, value, until)| {", "        let mut faded_slots = Vec::new();\n        rez.face_fades.retain(|&(record, value, until, slot)| {")
    edit(rez, "                renderer.records.set_rez(record, [0; 4]);", "                renderer.records.set_rez(record, [0; 4]);\n                faded_slots.push(slot);")
    edit(rez, "        if !rez.enabled {\n            let roots:", "        self.reclassify_slots(renderer, &faded_slots);\n        if !rez.enabled {\n            let roots:")
    edit(app, "self.scene.rez.enabled = rez_env.unwrap_or(!self.settings.classic_rez_effect && !self.settings.reduce_motion);", "self.scene.rez.enabled = self.settings.twilight_fae_mist && self.settings.twilight_mist_strength.is_finite() && self.settings.twilight_mist_strength > 0.0 && !self.settings.reduce_motion && rez_env.unwrap_or(!self.settings.classic_rez_effect);")
    edit(app, "            self.scene.rez.log = self.demo;", "            self.scene.set_twilight_mist(&mut gfx.renderer, self.scene.rez.enabled);\n            self.scene.rez.log = self.demo;")
    edit(app, "                let mut g = self.palette.aurora_gradient().map(|c| egui::Rgba::from(c).to_array());", '''                let strength = if self.settings.twilight_mist_strength.is_finite() { self.settings.twilight_mist_strength.clamp(0.0, 1.0) } else { 0.55 };
                // Effect content: moonlit lavender, warm motes and silver mist.
                let mut g = [[0.72, 0.61, 0.90, 4.0], [0.95, 0.85, 0.66, 1.0], [0.65, 0.73, 0.86, strength]];''')
    edit(app, "                g[0][3] = style;", "                let _ = style; // Legacy diagnostic style is superseded by Twilight mist.\n                g[0][3] = 4.0;")
    shader = "crates/aurora-render/src/shaders/object.wgsl"
    edit(shader, "fn rez_apply(rec: DrawRecord, in: VsOut, n: vec3<f32>, col: vec3<f32>) -> vec3<f32> {", "fn rez_apply(rec: DrawRecord, in: VsOut, n: vec3<f32>, col: vec3<f32>) -> vec3<f32> {\n    if (u32(frame.rez_gradient[0].w) == 4u && frame.rez_gradient[1].w >= 0.5) {\n        return twilight_mist_color(rec, in, col);\n    }")
    edit(shader, "fn rez_alpha(rec: DrawRecord, in: VsOut) -> f32 {", "fn rez_alpha(rec: DrawRecord, in: VsOut) -> f32 {\n    if (u32(frame.rez_gradient[0].w) == 4u && frame.rez_gradient[1].w >= 0.5) {\n        return twilight_mist_alpha(rec, in);\n    }")
    edit(shader, "fn rez_glow(rec: DrawRecord, in: VsOut) -> f32 {", "fn rez_glow(rec: DrawRecord, in: VsOut) -> f32 {\n    if (u32(frame.rez_gradient[0].w) == 4u) {\n        if (frame.rez_gradient[1].w < 0.5 || (rec.rez.y & 0xffu) == 0u) { return 0.0; }\n        let mist = twilight_mist(in.world_pos, f32(frame.anim_clock.x) * 0.001);\n        return mist.y * frame.rez_gradient[2].w * (1.0 - twilight_reveal(rec, in)) * 0.12;\n    }")
    write(shader, read(shader) + "\n" + (ROOT / "overlay/fae_mist.wgsl").read_text())

    updater = "crates/aurora-viewer/src/updater.rs"
    text = read(updater)
    start = text.index("pub fn checks_enabled() -> bool {")
    end = text.index("\n}\n", start) + 2
    text = text[:start] + '''pub fn checks_enabled() -> bool {
    // Twilight has no release feed or signing identity yet. It must never
    // offer, require or install an Aurora binary as its own update.
    false
}''' + text[end:]
    write(updater, text)

    # These creator grants name the upstream viewer. Retain notices, but do
    # not compile their tables into Twilight pending permission for this fork.
    packs = "crates/aurora-viewer/src/snapshot/lut_packs.rs"
    text = read(packs)
    text, n = re.subn(r"const FILES: &\[\(&str, &str, &\[u8\]\)\] = &\[.*?\n\];", "const FILES: &[(&str, &str, &[u8])] = &[];", text, count=1, flags=re.S)
    if n != 1:
        raise ValueError("Could not identify creator LUT registrations")
    start = text.index("    #[test]\n    fn every_table_of_every_pack_reads()")
    end = text.index("\n    /// A pack of one table", start)
    text = text[:start] + '''    #[test]
    fn twilight_has_no_creator_packs_without_a_fork_license() {
        assert!(FILES.is_empty());
        assert!(packs().is_empty());
        assert!(find("juicybomb/Muse - Velvet").is_none());
    }
''' + text[end:]
    write(packs, text)

    # Runtime product strings, not copyright comments, crate identifiers,
    # asset wire formats, protocol tags or the upstream NOTICE documents.
    for folder, suffix in [(source / "crates", ".rs"), (source / "blender", ".py")]:
        if not folder.exists():
            continue
        for path in sorted(folder.rglob("*" + suffix)):
            rel = path.relative_to(source).as_posix()
            old = read(rel)
            lines = []
            for line in old.splitlines(keepends=True):
                if not line.lstrip().startswith(("//", "#", "*")):
                    line = line.replace("Aurora Viewer", "Twilight Viewer")
                    line = line.replace("AuroraViewer", "TwilightViewer")
                    line = line.replace('"org", "Aurora", "TwilightViewer"', '"org", "Twilight", "TwilightViewer"')
                    line = line.replace("org.Aurora.TwilightViewer", "org.Twilight.TwilightViewer")
                lines.append(line)
            new = "".join(lines)
            if new != old:
                write(rel, new)
    # User-Agent is its own spelling, unlike the visible name.
    version = "crates/aurora-version/src/lib.rs"
    if "TwilightViewer/" not in read(version):
        raise ValueError("User-Agent was not isolated")
    if 'pub const CHANNEL: &str = "Twilight Viewer";' not in read("crates/aurora-net/src/login.rs"):
        raise ValueError("Login viewer channel was not isolated")
    if '"org", "Twilight", "TwilightViewer"' not in read(settings):
        raise ValueError("Twilight settings directory was not isolated")

    write("crates/aurora-i18n/build.rs", (ROOT / "overlay/locales_build.rs").read_text())
    locales = json.loads((ROOT / "overlay/locales.json").read_text())
    for path in locale_files(source):
        rel = path.relative_to(source).as_posix()
        original = read(rel)
        # The upstream team badge is attribution, not this fork's identity.
        text = "".join(line if line.startswith("nameplate-aurora-staff-tooltip =") else line.replace("Aurora Viewer", "Twilight Viewer") for line in original.splitlines(keepends=True))
        text = text.replace("aurora-viewer.org", "github.com/StarlightKawaii/Twilight-Viewer")
        if path.stem == "en":
            text = once(text, "import-local = Local previews", "import-local = Asset Workspace", rel)
        additions = locales.get(path.stem, {})
        if additions:
            text += "\n# Twilight additions\n" + "\n".join(f"{key} = {value}" for key, value in additions.items()) + "\n"
        write(rel, text)
    for lang in locales:
        if not (source / f"crates/aurora-i18n/locales/{lang}.ftl").exists():
            raise ValueError(f"Missing locale {lang}")

    from patch_studio import apply as apply_studio
    apply_studio(ROOT, read, write, edit)

    from patch_twilight14 import apply as apply_twilight14, brand_locale
    overrides=apply_twilight14(ROOT,read,write,edit)
    from patch_hud_pointer import apply as apply_hud_pointer
    apply_hud_pointer(ROOT,read,write,edit)
    from patch_preferences import apply as apply_preferences
    apply_preferences(ROOT,read,write,edit)
    from patch_tpv import apply as apply_tpv
    apply_tpv(ROOT,read,write,edit)
    from patch_first_person_menu import apply as apply_first_person_menu
    apply_first_person_menu(ROOT,read,write,edit)
    from patch_quit_style import apply as apply_quit_style
    apply_quit_style(ROOT,read,write,edit)
    from patch_visual_effects import apply as apply_visual_effects
    apply_visual_effects(ROOT,read,write,edit)
    from patch_camera_surfaces import apply as apply_camera_surfaces
    apply_camera_surfaces(ROOT,read,write,edit)
    from patch_hud_marble_nearby import apply as apply_hud_marble_nearby
    apply_hud_marble_nearby(ROOT,read,write,edit)
    from patch_cache_crowd import apply as apply_cache_crowd
    apply_cache_crowd(ROOT,read,write,edit)
    from patch_raster_ui import apply as apply_raster_ui
    apply_raster_ui(ROOT,read,write,edit)
    from patch_adaptive_detail import apply as apply_adaptive_detail
    apply_adaptive_detail(ROOT,read,write,edit)
    from patch_marble_pace import apply as apply_marble_pace
    apply_marble_pace(ROOT,read,write,edit)
    from patch_graphics_safety import apply as apply_graphics_safety
    apply_graphics_safety(ROOT,read,write,edit)
    from patch_firestorm_alpha import apply as apply_firestorm_alpha
    apply_firestorm_alpha(ROOT,read,write,edit)
    from patch_workspace_inventory import apply as apply_workspace
    from patch_toolbar_world_tags import apply as apply_toolbar
    from patch_rez_surface import apply as apply_rez
    apply_workspace(ROOT,read,write,edit)
    apply_toolbar(ROOT,read,write,edit)
    apply_rez(ROOT,read,write,edit)
    from patch_blocked_details import apply as apply_blocked_details
    apply_blocked_details(ROOT,read,write,edit)
    from patch_preview_detail_followup import apply as apply_preview_details
    apply_preview_details(ROOT,read,write,edit)
    from patch_workflow_controls import apply as apply_workflow
    apply_workflow(ROOT,read,write,edit)
    from patch_appearance_presence import apply as apply_presence
    apply_presence(ROOT,read,write,edit)
    # Preserve original attributions and explicitly identify the modifications.
    notice = "NOTICE.md"
    write(notice, read(notice) + "\n\n## Twilight Viewer modifications — 2026-11-29\n\n"
          "This is a modified build derived from Aurora Viewer v0.9.13. "
          "Twilight adds local first-person/building controls, inventory workspaces, fae mist, separate product "
          "identity and Mac packaging. Original notices above are preserved. "
          "Twilight modifications are GPL-3.0-or-later. No endorsement by the "
          "Aurora team, other viewer projects or Linden Lab is implied.\n")

    from patch_shared_ui import apply as apply_shared_ui
    apply_shared_ui(ROOT,read,write,edit)
    from patch_first_person_position import apply as apply_first_person_position
    apply_first_person_position(ROOT,read,write,edit)
    from patch_windows import apply as apply_windows, icon_bytes, vendor_intel
    apply_windows(ROOT,read,write,edit)
    from patch_chat_display import apply as apply_chat_display
    apply_chat_display(ROOT, read, write, edit)
    from patch_chat_dialog import apply as apply_chat_dialog
    apply_chat_dialog(ROOT, read, write, edit)
    from patch_photo_chat import apply as apply_photo_chat
    apply_photo_chat(ROOT, read, write, edit)
    from patch_first_person_dialogs import apply as apply_first_person_dialogs
    apply_first_person_dialogs(ROOT, read, write, edit)
    monitor_overview = 'crates/aurora-viewer/src/ui/monitor/overview.rs'
    edit(monitor_overview, '    alerts(ui, p, m, s);', '    frame_limiter_card(ui, p, s);\n    alerts(ui, p, m, s);')
    edit(monitor_overview, '        let busy: f32 = cpu[..6].iter().sum();\n        let gpu_total = s.parts.gpu.map(|g| g.iter().sum::<f32>());\n        let limit = if cpu[6] > s.frame_ms * 0.3 {\n            tr!("monitor-limited-waiting")\n        } else if gpu_total.is_some_and(|g| g > busy) {\n            tr!("monitor-limited-gpu")\n        } else {\n            tr!("monitor-limited-cpu")\n        };\n', "")
    edit(monitor_overview, '"{} · {limit}{thread}"', '"{}{thread}"')
    write(monitor_overview, read(monitor_overview) + (ROOT / "overlay/frame_limiter_card.rs").read_text())
    write("crates/aurora-viewer/src/ui/monitor/frame_limiter.rs", (ROOT / "overlay/frame_limiter.rs").read_text())
    monitor_locale = 'crates/aurora-i18n/locales/en.ftl'
    write(monitor_locale, read(monitor_locale) + (ROOT / "overlay/frame_limiter.ftl").read_text())
    from patch_station_weather import apply as apply_station_weather
    apply_station_weather(ROOT,read,write,edit)
    edit('crates/aurora-viewer/src/ui/login.rs', '                ui.label(RichText::new(text).size(12.5).color(col));\n                let (r, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());\n                img(ui, icons, icon, r, col);', '                if matches!(&info.version, VersionState::NotConfigured) {\n                    ui.hyperlink_to("Nightly", "https://www.starlightkawaii.com/twilight-viewer#photo-mode-update");\n                    ui.hyperlink_to("Stable", "https://www.starlightkawaii.com/twilight-viewer#downloads");\n                } else {\n                    ui.label(RichText::new(text).size(12.5).color(col));\n                    let (r, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());\n                    img(ui, icons, icon, r, col);\n                }')
    changes['assets/branding/twilight.ico']=icon_bytes(ROOT)
    changes.update(vendor_intel(ROOT))
    for path in locale_files(source):
        rel=path.relative_to(source).as_posix()
        strings = read(rel)
        for key, heading in (("twilight-transparency", "Twilight preferences"),
                             ("twilight-visual-effects", "Optional Twilight visual effects")):
            if path.stem in {"en", "fr", "ja"}:
                strings = once(strings, "\n" + key + " =", "\n\n# " + heading + "\n" + key + " =", rel)
        write(rel,brand_locale(strings,overrides,path.stem=="en"))
    changes["assets/branding/twilight-moon-trim.png"]=(ROOT/"assets/twilight-moon-trim.png").read_bytes()
    for name in ["twilight-fae-button.png","twilight-fae-frame.png"]:
        changes["assets/branding/"+name]=(ROOT/"assets"/name).read_bytes()

    for path, data in changes.items():
        dest = source / path
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(data)
    for patch_name in ("workspace-directory-photo.patch", "map-workspace.patch", "interface-preset.patch", "classic-menus.patch"):
        overlay_patch = ROOT / "overlay" / patch_name
        subprocess.run(
            ["patch", "--batch", "--forward", "--fuzz=0", "-p1", "-i", str(overlay_patch)],
            cwd=source, check=True,
        )
        for line in overlay_patch.read_text().splitlines():
            if line.startswith("+++ b/"):
                path = line.removeprefix("+++ b/")
                changes[path] = (source / path).read_bytes()

    from patch_personal_weather import apply as apply_personal_weather
    for path in apply_personal_weather(ROOT,source):
        changes[path] = (source / path).read_bytes()

    # Generate a separate product mark; do not ship the upstream wolf as ours.
    sys.path.insert(0, str(ROOT / "tools"))
    from brand_icon import write_brand
    for path in write_brand(source):
        changes[path.relative_to(source).as_posix()] = path.read_bytes()
    artwork = source / "assets/branding/twilight-login.png"
    artwork.write_bytes((ROOT / "assets/twilight-login.png").read_bytes())
    changes[artwork.relative_to(source).as_posix()] = artwork.read_bytes()
    result = {path: digest(data) for path, data in changes.items()}
    marker.write_text(json.dumps({"upstream": lock["commit"], "patch_sha256": patch_digest(), "files": result}, indent=2) + "\n")
    return result


def patch_digest() -> str:
    paths = [ROOT / "upstream.lock.json", *sorted((ROOT / "overlay").rglob("*")), *sorted((ROOT / "assets").rglob("*")), Path(__file__).resolve(), ROOT / "tools/brand_icon.py", ROOT / "tools/vendor_wgpu.py", ROOT / "tools/patch_studio.py", ROOT / "tools/patch_twilight14.py", ROOT / "tools/patch_hud_pointer.py", ROOT / "tools/patch_preferences.py", ROOT / "tools/patch_tpv.py", ROOT / "tools/patch_first_person_menu.py", ROOT / "tools/patch_quit_style.py", ROOT / "tools/patch_visual_effects.py", ROOT / "tools/patch_camera_surfaces.py", ROOT / "tools/patch_hud_marble_nearby.py", ROOT / "tools/patch_cache_crowd.py", ROOT / "tools/patch_raster_ui.py", ROOT / "tools/patch_adaptive_detail.py", ROOT / "tools/patch_marble_pace.py", ROOT / "tools/patch_graphics_safety.py", ROOT / "tools/patch_firestorm_alpha.py", ROOT / "tools/patch_workspace_inventory.py", ROOT / "tools/patch_toolbar_world_tags.py", ROOT / "tools/patch_rez_surface.py", ROOT / "tools/patch_blocked_details.py", ROOT / "tools/patch_preview_detail_followup.py", ROOT / "tools/patch_workflow_controls.py", ROOT / "tools/patch_appearance_presence.py", ROOT / "tools/patch_shared_ui.py", ROOT / "tools/patch_first_person_position.py", ROOT / "tools/patch_windows.py", ROOT / "tools/patch_chat_display.py", ROOT / "tools/patch_chat_dialog.py", ROOT / "tools/patch_photo_chat.py", ROOT / "tools/patch_first_person_dialogs.py"]
    paths.extend([ROOT / "tools/patch_station_weather.py", ROOT / "tools/patch_personal_weather.py", ROOT / "tools/weather_city_index.py"])
    # macOS adds AppleDouble sidecars on drives such as exFAT. They describe
    # filesystem metadata, not the patch, and can change when files are copied.
    return digest(b"".join(p.relative_to(ROOT).as_posix().encode() + b"\0" + p.read_bytes() for p in paths if p.is_file() and not p.name.startswith("._")))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    args = parser.parse_args()
    try:
        result = prepare(args.source)
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        print(f"Source preparation stopped: {error}", file=sys.stderr)
        return 1
    print(f"Prepared {len(result)} files for Twilight Viewer.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
