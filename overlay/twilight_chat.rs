//! Twilight's compact MMO shell around the existing conversation renderer.
//! Routing, drafts, permissions, voice and history remain in the normal code.
use super::*;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mode {
    #[default]
    Nearby,
    Ims,
    Groups,
}

pub(super) fn show(
    ui: &mut egui::Ui, p: &Palette, icons: &super::super::icons::Icons,
    emoji: &mut super::super::emoji::Emoji,
    pics: &HashMap<uuid::Uuid, egui::TextureHandle>, gestures: &crate::gestures::Manager,
    world: &mut World, st: &mut ChatUi, actions: &mut Vec<ConvAction>, own_name: &str,
) {
    if st.selected != st.twilight_last_selected {
        st.twilight_mode = match st.selected {
            None => Mode::Nearby,
            Some(id) if world.is_group_session(&id) => Mode::Groups,
            Some(_) => Mode::Ims,
        };
    }
    let sessions = st.reorder.sessions(world);
    ui.horizontal(|ui| {
        for (mode, label) in [(Mode::Nearby, "Nearby"), (Mode::Ims, "IMs"), (Mode::Groups, "Groups")] {
            let unread: usize = sessions.iter().filter(|(id, _)| match mode {
                Mode::Nearby => false,
                Mode::Ims => !world.is_group_session(id),
                Mode::Groups => world.is_group_session(id),
            }).map(|(_, unread)| *unread).sum();
            let title = if unread == 0 { label.to_owned() } else { format!("{label} ({unread})") };
            if ui.selectable_label(st.twilight_mode == mode, title).clicked() {
                st.twilight_mode = mode;
                let selected = sessions.iter().find(|(id, _)| match mode {
                    Mode::Nearby => false,
                    Mode::Ims => !world.is_group_session(id),
                    Mode::Groups => world.is_group_session(id),
                }).map(|(id, _)| *id);
                st.select_tab(selected);
                st.contacts = false;
            }
        }
    });
    let mode = st.twilight_mode;
    let filtered: Vec<_> = sessions.iter().filter(|(id, _)| match mode {
        Mode::Nearby => false,
        Mode::Ims => !world.is_group_session(id),
        Mode::Groups => world.is_group_session(id),
    }).copied().collect();
    if mode != Mode::Nearby {
        if filtered.is_empty() {
            st.twilight_last_selected = st.selected;
            ui.add_space(12.0);
            ui.label(match mode {
                Mode::Ims => "Open an IM from a resident's menu or your contacts.",
                _ => "Open group chat from your groups list.",
            });
            return;
        }
        if !filtered.iter().any(|(id, _)| Some(*id) == st.selected) {
            st.select_tab(Some(filtered[0].0));
        }
        if filtered.len() > 1 {
            egui::ScrollArea::horizontal().id_salt("twilight-chat-tabs").show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (id, unread) in &filtered {
                        let title = sidebar::tab_title(world, id);
                        let title = if *unread == 0 { title } else { format!("{title} ({unread})") };
                        if ui.selectable_label(st.selected == Some(*id), title).clicked() {
                            st.select_tab(Some(*id));
                        }
                    }
                });
            });
        }
    }
    st.contacts = false;
    st.twilight_last_selected = st.selected;
    let height = ui.available_height().max(140.0);
    classic_pane(ui, p, icons, emoji, pics, gestures, world, st, actions, height, own_name);
}
