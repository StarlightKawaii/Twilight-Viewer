//! Character-sheet layout: actual attachment points around a 3D avatar.
use super::appearance::items;
use crate::{theme::Palette, world::World};
use egui::{RichText, Vec2};
use uuid::Uuid;
#[derive(Clone, Default)]
struct State {
    twilight_view: aurora_render::preview::View,
    selected_item: Option<Uuid>,
    show_empty: bool,
}
#[derive(Clone, Default)]
struct Data {
    used: usize,
    blocked: bool,
    hidden: bool,
    groups: Vec<Vec<(u8, String, Vec<(Uuid, String)>)>>,
}
const DATA: &str = "twilight-equipment-data";
const STATE: &str = "twilight-equipment-view";
const MENU: &str = "twilight-equipment-menu";
pub(crate) fn take_menu_request(ctx: &egui::Context) -> Option<(Uuid, egui::Pos2)> {
    ctx.data_mut(|d| d.remove_temp(egui::Id::unique(MENU)))
}
pub(crate) fn draw(ui: &mut egui::Ui, p: &Palette) -> bool {
    let mut state = ui
        .ctx()
        .data(|d| d.get_temp::<State>(egui::Id::unique(STATE)))
        .unwrap_or_default();
    let data = ui
        .ctx()
        .data(|d| d.get_temp::<Data>(egui::Id::unique(DATA)))
        .unwrap_or_else(|| Data {
            groups: vec![Vec::new(); 11],
            ..Default::default()
        });
    let result = draw_inner(ui, p, &data, &mut state);
    ui.ctx()
        .data_mut(|d| d.insert_temp(egui::Id::unique(STATE), state));
    result
}
const LEFT: [(&str, &[&str]); 5] = [
    (
        "Head and face",
        &[
            "skull", "head", "eye", "ear", "nose", "mouth", "chin", "jaw", "tongue",
        ],
    ),
    ("Neck and chest", &["neck", "chest", "pec"]),
    (
        "Left arm and hand",
        &[
            "left shoulder",
            "left upper arm",
            "left forearm",
            "left hand",
            "left ring",
            "left finger",
        ],
    ),
    (
        "Waist and root",
        &["spine", "stomach", "avatar center", "root"],
    ),
    (
        "Left leg and foot",
        &[
            "left hip",
            "left upper leg",
            "left lower leg",
            "left foot",
            "left hind",
        ],
    ),
];
const RIGHT: [(&str, &[&str]); 5] = [
    ("Back and wings", &["wing", "tail"]),
    ("Shoulders", &["shoulder"]),
    (
        "Right arm and hand",
        &[
            "right upper arm",
            "right forearm",
            "right hand",
            "right ring",
            "right finger",
        ],
    ),
    ("Pelvis and groin", &["pelvis", "groin"]),
    (
        "Right leg and foot",
        &[
            "right hip",
            "right upper leg",
            "right lower leg",
            "right foot",
            "right hind",
        ],
    ),
];
fn category(name: &str) -> usize {
    let name = name.to_lowercase();
    for (i, (_, keys)) in LEFT.iter().chain(RIGHT.iter()).enumerate() {
        if keys.iter().any(|key| name.contains(key)) {
            return i;
        }
    }
    8
}
pub(crate) fn publish(ctx: &egui::Context, world: &World) {
    let points = world.worn_attachment_points();
    let mut groups: Vec<Vec<(u8, String, Vec<(Uuid, String)>)>> = vec![Vec::new(); 11];
    for (point, attach) in &world.avatar_lib.attach_points {
        let name = world
            .avatar_lib
            .attach_names
            .get(point)
            .map(|s| items::point_name(s).to_owned())
            .unwrap_or_else(|| format!("Point {point}"));
        let group = if attach.hud { 10 } else { category(&name) };
        let mut worn: Vec<_> = points
            .iter()
            .filter(|(_, p)| **p == *point)
            .map(|(id, _)| {
                let name = world
                    .inventory
                    .items
                    .get(id)
                    .map(|it| it.name.clone())
                    .or_else(|| world.temp_attachment_names.get(id).map(str::to_owned))
                    .unwrap_or_else(|| "Temporary attachment".into());
                (*id, name)
            })
            .collect();
        worn.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
        if world.rlva.has("showinv") {
            worn.clear();
        }
        groups[group].push((*point, name, worn));
    }
    for group in &mut groups {
        group.sort_by(|a, b| a.1.cmp(&b.1));
    }
    let data = Data {
        used: points.len(),
        blocked: world.rlva_studio_refused(),
        hidden: world.rlva.has("showinv"),
        groups,
    };
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(DATA), data));
}
fn draw_inner(ui: &mut egui::Ui, p: &Palette, data: &Data, st: &mut State) -> bool {
    let mut outfits = false;
    st.twilight_view.background = [
        p.field.r() as f32 / 255.0,
        p.field.g() as f32 / 255.0,
        p.field.b() as f32 / 255.0,
        1.0,
    ];
    let used = data.used;
    let free = 38usize.saturating_sub(used);
    let groups = &data.groups;
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(format!("Attachments: {used} / 38 · {free} free")).color(if used >= 38 {
                p.warn
            } else {
                p.ink
            }),
        );
        if ui.button("Outfits and layers").clicked() {
            outfits = true;
        }
        if ui.button("Reset view").clicked() {
            st.twilight_view.reset_camera();
        }
        ui.checkbox(&mut st.show_empty, "Show empty points");
    });
    ui.small("Drag to rotate · Scroll to zoom · 38 attachments shared with HUDs");
    if data.hidden {
        ui.small("Item names are hidden by your current RLVa restrictions.");
    }
    let h = (ui.available_height() - 64.0).clamp(210.0, 620.0);
    let side = (ui.available_width() * 0.25).clamp(104.0, 180.0);
    let center = (ui.available_width() - side * 2.0 - 24.0).max(100.0);
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(side);
            for (i, (label, _)) in LEFT.iter().enumerate() {
                card(ui, p, st, label, &groups[i], h / 5.0 - 4.0, i);
            }
        });
        ui.vertical(|ui| {
            ui.set_width(center);
            if data.blocked {
                ui.add_sized(
                    Vec2::new(center, h),
                    egui::Label::new(
                        "Avatar preview is unavailable under the current RLVa restrictions.",
                    ),
                );
            } else if let Some(model) = crate::twilight_dressing::model(ui.ctx()) {
                let preview = aurora_render::preview::paint(
                    ui,
                    egui::Id::unique("twilight-avatar-preview"),
                    model,
                    &mut st.twilight_view,
                    Vec2::new(center, h),
                );
                ui.painter().rect_stroke(
                    preview.rect,
                    16,
                    egui::Stroke::new(1.0, p.violet_light.gamma_multiply(0.5)),
                    egui::StrokeKind::Inside,
                );
            } else {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(center, h), egui::Sense::hover());
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "Loading your avatar…",
                    egui::FontId::proportional(14.0),
                    p.muted,
                );
            }
        });
        ui.vertical(|ui| {
            ui.set_width(side);
            for (i, (label, _)) in RIGHT.iter().enumerate() {
                card(ui, p, st, label, &groups[i + 5], h / 5.0 - 4.0, i + 5);
            }
        });
    });
    ui.collapsing("HUD attachment points", |ui| {
        card(ui, p, st, "HUDs", &groups[10], 140.0, 10);
    });
    outfits
}
fn card(
    ui: &mut egui::Ui,
    p: &Palette,
    st: &mut State,
    label: &str,
    points: &[(u8, String, Vec<(Uuid, String)>)],
    height: f32,
    index: usize,
) {
    let count: usize = points.iter().map(|(_, _, items)| items.len()).sum();
    egui::Frame::new().fill(p.field).corner_radius(10).stroke(egui::Stroke::new(1.0,p.violet_light.gamma_multiply(0.45))).inner_margin(7).show(ui,|ui| {
        ui.set_width(ui.available_width());
        ui.add(egui::Label::new(RichText::new(format!("{label} · {count}")).size(12.0).color(p.violet_pale)).truncate()).on_hover_text(label);
        egui::ScrollArea::vertical().id_salt(("twilight-slot-list",index)).max_height((height-32.0).max(12.0)).min_scrolled_height((height-32.0).max(12.0)).show(ui,|ui| {
            if !st.show_empty && count==0 {ui.small(RichText::new("Nothing attached here").color(p.muted_dim));}
            for (point,name,items) in points {
                if items.is_empty() && !st.show_empty {continue;}
                ui.push_id(point,|ui| {
                    if items.is_empty() {ui.small(RichText::new(format!("{name} · Empty")).color(p.muted_dim));}
                    else {
                        ui.label(RichText::new(format!("{name} ({})",items.len())).size(11.5).color(p.amber));
                        for (id,item_name) in items {
                            ui.push_id(id,|ui| {
                            let resp=ui.selectable_label(st.selected_item==Some(*id),item_name);
                            if resp.clicked() {st.selected_item=Some(*id);}
                            if resp.secondary_clicked() {
                                st.selected_item=Some(*id);
                                let pos=resp.interact_pointer_pos().unwrap_or(resp.rect.center());
                                ui.ctx().data_mut(|d|d.insert_temp(egui::Id::unique(MENU),(*id,pos)));
                            }
                            resp.on_hover_text(format!("Attached at {name}. Shared attachment capacity: 38 total."));
                            });
                        }
                    }
                });
            }
        });
    });
    ui.add_space(4.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn twilight_preferences_right_click_uses_item_uuid_with_duplicate_names() {
        let mut frames = crate::ui::widgets::elide_tests::Frames::new();
        let theme = crate::theme::Theme::default();
        theme.apply(&frames.ctx, 1.0);
        let p = theme.palette();
        let mut state = State::default();
        let first = Uuid::from_u128(1);
        let second = Uuid::from_u128(2);
        let points = vec![(
            1,
            "Chest".into(),
            vec![
                (first, "Same attachment".into()),
                (second, "Same attachment".into()),
            ],
        )];
        let labels = frames.run(Vec::new(), |ui| {
            card(ui, &p, &mut state, "Chest", &points, 220.0, 0)
        });
        let pos = labels
            .iter()
            .filter(|t| t.source == "Same attachment")
            .nth(1)
            .expect("second row")
            .rect
            .center();
        for pressed in [true, false] {
            frames.run(
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Secondary,
                        pressed,
                        modifiers: egui::Modifiers::default(),
                    },
                ],
                |ui| card(ui, &p, &mut state, "Chest", &points, 220.0, 0),
            );
        }
        assert_eq!(state.selected_item, Some(second));
        let (id, _) = take_menu_request(&frames.ctx).expect("normal attachment menu requested");
        assert_eq!(id, second);
        assert!(
            take_menu_request(&frames.ctx).is_none(),
            "consume each request once"
        );
    }
}
