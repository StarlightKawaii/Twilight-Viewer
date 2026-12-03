#![allow(dead_code)]
use egui::{Pos2, Rect};
use uuid::Uuid;
const HOLD_DELAY: f64 = 0.5;
const SHEET_HOLD_SECONDS: f64 = 1.1;
const HOLD_SLOP: f32 = 6.0;
fn paint_hold(_: &egui::Ui, _: Rect, _: Pos2, _: f32) {}
fn hold_spread(_held: f64) -> f32 {
    0.0
}
mod ui {
    pub mod call_invite {
        #[derive(Clone)]
        pub struct PersonDrag(pub uuid::Uuid);
    }
    pub mod twilight_workspace_layout {
        pub fn people(ctx: &egui::Context) -> bool {
            ctx.data(|d| d.get_temp::<bool>(egui::Id::unique("workspace")))
                .unwrap_or(true)
        }
    }
    pub mod contacts {
        pub fn click_select(
            sel: &mut Vec<uuid::Uuid>,
            anchor: &mut Option<uuid::Uuid>,
            _: &[uuid::Uuid],
            id: uuid::Uuid,
            mods: egui::Modifiers,
        ) {
            if mods.command {
                if let Some(i) = sel.iter().position(|v| *v == id) {
                    sel.remove(i);
                } else {
                    sel.push(id);
                }
            } else {
                *sel = vec![id];
            }
            *anchor = Some(id);
        }
    }
}
mod actual {
    use super::*;
    include!(env!("TWILIGHT_ROWS_SELECT"));
}
fn run_click(mods: egui::Modifiers, workspace: bool) -> (bool, Vec<Uuid>) {
    let ctx = egui::Context::default();
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("workspace"), workspace));
    let id = Uuid::from_u128(1);
    let mut sel = vec![];
    let mut anchor = None;
    let mut point = Pos2::ZERO;
    let mut opened = false;
    for i in 0..5 {
        let mut events = match i {
            3 => vec![
                egui::Event::PointerMoved(point),
                egui::Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: mods,
                },
            ],
            4 => vec![egui::Event::PointerButton {
                pos: point,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: mods,
            }],
            _ => vec![],
        };
        events.insert(0, egui::Event::ModifiersChanged(mods));
        let _ = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0))),
                time: Some(i as f64 / 60.0),
                events,
                ..Default::default()
            },
            |ui| {
                let r = ui.add_sized(
                    [240.0, 32.0],
                    egui::Button::new("Example person").sense(egui::Sense::click_and_drag()),
                );
                point = r.rect.center();
                opened |= actual::select(ui, &r, &mut sel, &mut anchor, &[id], id).sheet;
            },
        );
    }
    (opened, sel)
}
#[test]
fn ordinary_click_opens_person_and_keeps_multiselect_modifiers() {
    assert!(run_click(Default::default(), true).0);
    assert!(
        !run_click(
            egui::Modifiers {
                command: true,
                ..Default::default()
            },
            true
        )
        .0
    );
    assert!(
        !run_click(
            egui::Modifiers {
                shift: true,
                ..Default::default()
            },
            true
        )
        .0
    );
    assert!(!run_click(Default::default(), false).0);
}
