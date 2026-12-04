//! Twilight's conversation pane inside the same sidebar layout as Compact.
use super::*;

pub(super) fn show(
    ui: &mut egui::Ui, p: &Palette, icons: &super::super::icons::Icons,
    emoji: &mut super::super::emoji::Emoji,
    pics: &HashMap<uuid::Uuid, egui::TextureHandle>, gestures: &crate::gestures::Manager,
    world: &mut World, st: &mut ChatUi, actions: &mut Vec<ConvAction>,
) {
    let own_name = world.own_name();
    super::super::twilight_workflow_controls::padded(ui, 5.0, |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(5.0, 3.0);
        let reveal = st.twilight_last_selected != st.selected;
        egui::ScrollArea::horizontal().id_salt("twilight-conversation-names").show(ui, |ui| {
            ui.horizontal(|ui| {
                for id in sidebar::tab_order(world, st) {
                    if st.popped.contains(id) { continue; }
                    let name = id.map_or_else(|| aurora_i18n::tr!("common-nearby-chat").to_owned(), |id| sidebar::tab_title(world, &id));
                    ui.push_id(id, |ui| {
                        let selected = st.selected == id;
                        let tab = ui.selectable_label(selected, name);
                        if reveal && selected { tab.scroll_to_me(Some(egui::Align::Center)); }
                        if tab.clicked() { st.select_tab(id); }
                    });
                }
            });
        });
        st.twilight_last_selected = st.selected;
        let height = ui.available_height().max(140.0);
        classic_pane(ui, p, icons, emoji, pics, gestures, world, st, actions, height, &own_name);
    });
}

/// Only read the radar while the list is open. Match the People window's
/// nearby and name restrictions, then use its normal permission-checked IM action.
pub(super) fn people(ui: &mut egui::Ui, p: &Palette, world: &World, actions: &mut Vec<ConvAction>) {
    let title = aurora_i18n::tr!("common-people");
    let size = egui::vec2(ui.available_width(), 24.0);
    let button = sidebar::square_button(ui, p, "twilight-chat-people", "users", title, size, false);
    egui::Popup::menu(&button).show(|ui| {
        ui.set_min_width(160.0);
        ui.strong(aurora_i18n::tr!("twilight-chat-nearby-people"));
        if world.rlva.has("shownames") || world.rlva.has("shownearby") {
            ui.label(aurora_i18n::tr!("rlva-blocked-nearby"));
            return;
        }
        let residents = crate::ui::people::nearby(world);
        if residents.is_empty() {
            ui.label(aurora_i18n::tr!("radar-empty"));
            return;
        }
        egui::ScrollArea::vertical().max_height(230.0).show(ui, |ui| {
            for (id, name, _, _) in residents {
                ui.push_id(id, |ui| {
                    let can_im = world.rlva_can_start_im(id);
                    if ui.add_enabled(can_im, egui::Button::new(name)).clicked() {
                        actions.push(ConvAction::People(crate::ui::people::PeopleAction::OpenIm(id)));
                        ui.close();
                    }
                });
            }
        });
    });
}
