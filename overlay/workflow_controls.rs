//! Predictable, compact controls. Native popups, photo state and safety stay authoritative.
use crate::theme::Palette;
use egui::{Response, Ui, Vec2};

pub(crate) fn menu_heading(ui: &mut Ui, label: &str) -> Response {
    let font = egui::FontId::proportional(13.0);
    let width = ui
        .fonts_mut(|f| f.layout_no_wrap(label.to_owned(), font.clone(), ui.visuals().text_color()))
        .size()
        .x
        + 24.0;
    ui.add(
        egui::Button::new(egui::RichText::new(label).font(font))
            .frame(false)
            .min_size(Vec2::new(width, 26.0)),
    )
}
pub(crate) fn center_start(ui: &mut Ui, widths: &[f32]) {
    let total = widths.iter().sum::<f32>()
        + ui.spacing().item_spacing.x * widths.len().saturating_sub(1) as f32;
    ui.add_space(((ui.available_width() - total) * 0.5).max(0.0));
}
pub(crate) fn blur(ui: &mut Ui, p: &Palette, on: &mut bool, enabled: bool) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.label(aurora_i18n::tr!("twilight-photo-blur"));
        changed = ui
            .add_enabled_ui(enabled, |ui| super::widgets::switch(ui, p, on))
            .inner
            .changed();
    });
    ui.small(aurora_i18n::tr!("twilight-photo-blur-tip"));
    changed
}
pub(crate) fn quality(
    ui: &mut Ui,
    p: &Palette,
    on: &mut bool,
    warned: &mut bool,
    enabled: bool,
) -> bool {
    let safe = crate::graphics_safety::current().photo_boost;
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.label(aurora_i18n::tr!("twilight-photo-quality"));
        changed = ui
            .add_enabled_ui(enabled && safe, |ui| super::widgets::switch(ui, p, on))
            .inner
            .changed();
    });
    if changed && *on {
        *warned = true;
    }
    ui.small(aurora_i18n::tr!("twilight-photo-quality-tip"));
    if !safe {
        ui.small(aurora_i18n::tr!("twilight-photo-quality-limited"));
    }
    changed
}
/// Stay inside the body even when its controls wrap or its HUD section opens.
pub(crate) fn equipment_size(available: Vec2, hud_open: bool) -> (f32, f32, f32) {
    let gap = 16.0;
    let side = (available.x * 0.29)
        .clamp(60.0, 180.0)
        .min((available.x - gap).max(1.0) * 0.4);
    let center = (available.x - side * 2.0 - gap).max(1.0).min(300.0);
    let height = (available.y - if hud_open { 185.0 } else { 45.0 }).clamp(20.0, 420.0);
    (side, center, height)
}
/// Keep the outstretched arms visible in a tall, narrow avatar pane.
/// The stored zoom remains relative to this fit when the pane is resized.
pub(crate) fn avatar_fit_zoom(size: Vec2) -> f32 {
    (size.y / size.x.max(1.0)).clamp(1.0, 5.0)
}

/// Five seconds for each entry into first person. Opening a menu or holding
/// Alt does not restart the timer. The final half-second fades gently.
pub(crate) fn hint_alpha(ctx: &egui::Context, active: bool) -> f32 {
    let key = egui::Id::unique("twilight-first-person-hint-time");
    let now = ctx.input(|i| i.time);
    let (was, started) = ctx
        .data(|d| d.get_temp::<(bool, f64)>(key))
        .unwrap_or((false, now));
    let started = if active && !was { now } else { started };
    ctx.data_mut(|d| d.insert_temp(key, (active, started)));
    if !active {
        return 0.0;
    }
    ((5.0 - (now - started)) / 0.5).clamp(0.0, 1.0) as f32
}

/// Reserve the existing body; padding cannot make the parent window grow.
pub(crate) fn padded<R>(ui:&mut Ui,padding:f32,body:impl FnOnce(&mut Ui)->R)->R {
    let outer=ui.available_rect_before_wrap();
    let inner=outer.shrink(padding.min(outer.width().min(outer.height()).max(0.0)*0.25));
    ui.allocate_rect(outer,egui::Sense::hover());
    let mut child=ui.new_child(egui::UiBuilder::new().id_salt("twilight-padded-body").max_rect(inner));
    child.set_clip_rect(inner.intersect(ui.clip_rect()));body(&mut child)
}
