//! Esc opens this system menu. The world and network keep running.
use super::*;
impl App {
    pub(super) fn show_twilight_main_menu(
        &mut self,
        ctx: &egui::Context,
        p: &crate::theme::Palette,
    ) {
        if !self.in_world() || !self.twilight_input.main_menu {
            return;
        }
        let mut chosen = 0;
        let shown = egui::Modal::new(egui::Id::unique("twilight-main-menu"))
            .frame(ui::twilight_fae::surface(p))
            .show(ctx, |ui| {
                ui.set_width(330.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Twilight")
                            .size(26.0)
                            .color(p.violet_pale),
                    );
                    ui::twilight_art::header(ui);
                });
                ui.label(egui::RichText::new("Main Menu").size(15.0).color(p.muted));
                ui.add_space(12.0);
                for (code, label) in [
                    (1, "Return to world"),
                    (7, "Quick Preferences"),
                    (2, "Settings"),
                    (3, "Keyboard and mouse"),
                    (4, "About Twilight Viewer"),
                    (5, "Log out"),
                    (6, "Quit viewer"),
                ] {
                    if ui::twilight_fae::button(ui, p, label, egui::vec2(330.0, 40.0), code == 1)
                        .clicked()
                    {
                        chosen = code;
                    }
                    ui.add_space(5.0);
                }
                ui.add_space(6.0);
                ui.small("Esc · Main Menu     Hold Alt · Free mouse");
            });
        ui::twilight_fae::border(ctx, shown.response.layer_id, shown.response.rect);
        if chosen == 0 {
            return;
        }
        self.twilight_input.main_menu = false;
        match chosen {
            1 => {}
            2 | 3 => {
                self.twilight_input.settings_from_menu = true;
                self.options_ui.open(
                    if chosen == 2 {
                        ui::options::Page::Layout
                    } else {
                        ui::options::Page::Controls
                    },
                    0,
                );
                self.panels.settings = true;
            }
            7 => self.twilight_input.quick_prefs = true,
            4 => self.panels.about = true,
            5 => {
                self.ik_editor.stop_editing();
                self.want_scene_capture = true;
                self.release_bridge();
                self.net.send(NetCommand::Logout);
                self.world
                    .system_message(aurora_i18n::tr!("app-logging-out"));
            }
            6 => self.request_exit(),
            _ => {}
        }
    }
    pub(super) fn twilight_select_screen(&mut self, requested: Option<u8>) {
        let tab = requested.and_then(ui::twilight_workspace_layout::normalized);
        if requested == Some(5) {
            let me = self.world.agent_id;
            ui::twilight_workspace_layout::select(&self.egui_ctx, ui::twilight_workspace_layout::Detail::Person(me), 0);
            self.people_ui.open_sheet(me);
            self.profile_ui.open_in(&mut self.world, crate::world::names::NameScope::Roster, me);
            self.panels.people_tab = ui::people::TAB_FRIENDS;
        } else if requested == Some(3) {
            self.panels.people_tab = ui::people::TAB_GROUPS;
        }
        self.twilight_input.workspace = tab;
        if !ui::twilight_screen::detached(&self.egui_ctx) { self.panels.inventory = tab == Some(0); }
        self.panels.appearance = tab == Some(6);
        self.panels.places = tab == Some(1);
        self.panels.world_map = tab == Some(1) && !self.rlva_refuses_shortcut(Action::WorldMap);
        self.panels.people = tab == Some(2);
    }
    pub(super) fn twilight_workspace_frame(&mut self) {
        self.twilight_attachment_menu();
        ui::twilight_screen::publish_profile(&self.egui_ctx, self.world.agent_id);
        let enabled = self.settings.twilight_mmo_interface && self.in_world();
        if !enabled { ui::twilight_screen::publish(&self.egui_ctx, false, None); return; }
        if let Some(request) = ui::twilight_screen::take_request(&self.egui_ctx) {
            if request == 255 { self.twilight_select_screen(None); }
            else if ui::twilight_workspace_layout::normalized(request).is_some() {
                if request == 0 { ui::twilight_screen::set_detached(&self.egui_ctx, false); }
                let permitted = match request {
                    0 => !self.rlva_refuses_shortcut(Action::Inventory),
                    6 => !self.rlva_refuses_shortcut(Action::Appearance),
                    _ => true,
                };
                if permitted {
                    if request == 6 { self.appearance_ui.twilight_open_preview(); }
                    if request == 2 {
                        if let Some(ui::twilight_workspace_layout::Detail::Person(id)) = ui::twilight_workspace_layout::target(&self.egui_ctx) {
                            if self.people_ui.sheet != Some(id) { self.people_ui.open_sheet(id); }
                            if self.panels.people_tab == ui::people::TAB_GROUPS { self.panels.people_tab = ui::people::TAB_NEARBY; }
                        }
                    }
                    self.twilight_select_screen(Some(request));
                }
            }
        }
        if self.egui_ctx.data_mut(|d| d.remove_temp::<bool>(egui::Id::unique("twilight-open-outfits"))).unwrap_or(false) {
            self.appearance_ui.twilight_open_outfits(); self.panels.appearance = true;
        }
        let panels = [
            self.panels.inventory && !ui::twilight_screen::detached(&self.egui_ctx),
            self.panels.world_map || self.panels.places,
            self.panels.people, false, false, false, self.panels.appearance,
        ];
        let current = self.twilight_input.workspace;
        let newly_open = panels.iter().enumerate().find(|(i,on)| **on && Some(*i as u8) != current).map(|(i,_)| i as u8);
        if let Some(tab) = newly_open { self.twilight_select_screen(Some(tab)); }
        else if current.is_some_and(|i| !panels.get(usize::from(i)).copied().unwrap_or(false)) { self.twilight_select_screen(None); }
        ui::twilight_screen::publish(&self.egui_ctx, true, self.twilight_input.workspace);
        ui::twilight_workspace_layout::map_panels(&self.egui_ctx, self.panels.world_map && self.panels.places);
        if self.twilight_input.settings_from_menu && !self.panels.settings {
            self.twilight_input.settings_from_menu = false; self.twilight_input.main_menu = true;
        }
    }
}

impl App {
    pub(super) fn show_twilight_quick_prefs(
        &mut self,
        ctx: &egui::Context,
        p: &crate::theme::Palette,
    ) {
        if !self.in_world() || !self.twilight_input.quick_prefs {
            return;
        }
        let mut open = true;
        let mut changed = false;
        let mut full = false;
        let mut environments = false;
        let mut time = self.panels.time_of_day;
        ui::widgets::Floater::new(
            "twilight-quick-prefs",
            "Quick Preferences",
            egui::pos2(24.0, 100.0),
            egui::vec2(340.0, 470.0),
        )
        .show(ctx, p, &mut open, |ui| {
            ui::twilight_art::header(ui);
            ui.label(egui::RichText::new("View and movement").color(p.violet_pale));
            changed |= ui
                .add(
                    egui::Slider::new(&mut self.settings.draw_distance, 32.0..=512.0)
                        .clamping(egui::SliderClamping::Edits)
                        .text("Draw distance")
                        .suffix(" m"),
                )
                .changed();
            changed |= ui
                .checkbox(
                    &mut self.settings.twilight_small_steps,
                    "Small walking steps",
                )
                .changed();
            ui.separator();
            ui.label(egui::RichText::new("Sound").color(p.violet_pale));
            changed |= ui
                .add(
                    egui::Slider::new(&mut self.settings.audio.volume[0], 0.0..=1.0)
                        .text("Main volume"),
                )
                .changed();
            ui.separator();
            ui.label(egui::RichText::new("Environment").color(p.violet_pale));
            ui.add_enabled_ui(!self.world.eep.rlva_locked, |ui| {
                let names = ui::bars::time_of_day();
                egui::ComboBox::from_id_salt("twilight-quick-light")
                    .selected_text(names[usize::from(time).min(5)])
                    .show_ui(ui, |ui| {
                        for (i, label) in names.iter().enumerate() {
                            ui.selectable_value(&mut time, i as u8, *label);
                        }
                    });
            });
            environments = ui
                .add_enabled(
                    !self.rlva_environment_windows_locked(),
                    egui::Button::new("Saved environments…"),
                )
                .clicked();
            ui.separator();
            ui.label(egui::RichText::new("Fae effects").color(p.violet_pale));
            changed |= ui
                .checkbox(
                    &mut self.settings.twilight_fae_mist,
                    "Animated arrival mist",
                )
                .changed();
            changed |= ui
                .add(
                    egui::Slider::new(&mut self.settings.twilight_mist_strength, 0.0..=1.0)
                        .text("Mist strength"),
                )
                .changed();
            if self.settings.reduce_motion {
                ui.small("Reduced Motion currently turns world effects off.");
            }
            ui.separator();
            full = ui::twilight_fae::button(
                ui,
                p,
                "Full Settings",
                egui::vec2(ui.available_width(), 36.0),
                false,
            )
            .clicked();
        });
        if time != self.panels.time_of_day && !self.world.eep.rlva_locked {
            if time == 0 {
                self.world.eep.clear_local();
            }
            self.panels.time_of_day = time;
        }
        if environments && !self.rlva_environment_windows_locked() {
            self.panels.environment = true;
        }
        if full {
            self.panels.settings = true;
            self.options_ui.open(ui::options::Page::Layout, 0);
            open = false;
        }
        self.twilight_input.quick_dirty |= changed;
        if self.twilight_input.quick_dirty && (!open || !ctx.input(|i| i.pointer.any_down())) {
            self.twilight_input.quick_dirty = false;
            if !self.demo {
                self.settings.save();
            }
        }
        self.twilight_input.quick_prefs = open;
    }
}
