//! Clear settings categories, separate from the MMO's working-page tabs.
use super::*;
const SECTIONS:&[(&str,&[&str])]=&[
    ("Inventory",&["inventory"]),
    ("Maps and places",&["maps"]),
    ("People",&["avatars"]),
    ("Groups and chat",&["chat"]),
    ("Camera and movement",&["camera","controls","gamepad","game-controls","vr"]),
    ("Building",&["build"]),
    ("Photography",&["graphics","fun"]),
    ("Sound and media",&["sound","media"]),
    ("Privacy",&["privacy","protections","rlva"]),
    ("Interface",&["layout","appearance","accessibility","shortcuts","commands","confirmations"]),
    ("System",&["system","network"]),
];
pub(super) fn entries(ui:&mut egui::Ui,p:&Palette,st:&mut OptionsUi,searching:bool) {
    for (label,keys) in SECTIONS {
        let active=keys.contains(&st.page.key()) && !st.modified_view;
        let text=egui::RichText::new(*label).size(13.5).color(if active {p.ink} else {p.muted});
        let response=ui.add_sized([ui.available_width(),32.0],egui::Button::new(text).fill(if active {p.raised} else {p.field}));
        if response.clicked() {
            if let Some((page,tab))=Page::parse(keys[0]) {st.open(page,tab);}
        }
        if (active && keys.len()>1) || searching {
            for key in *keys {
                let Some((page,_))=Page::parse(key) else {continue;};
                if searching && st.counts.hits(page)==0 {continue;}
                let entry=ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.add_sized([ui.available_width(),30.0],egui::Button::new(egui::RichText::new(page.name()).size(13.0)).selected(st.page==page && !st.modified_view))
                }).inner;
                if entry.clicked() {st.open(page,0);}
            }
        }
        ui.add_space(3.0);
    }
}
