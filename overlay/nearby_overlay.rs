//! Background-free nearby radar rows, anchored below the visible compass.
use crate::{
    theme::Palette,
    world::{World, radar::Radar},
};
use egui::{Color32, Rect};

fn in_range(distance: Option<f32>, range: f32) -> bool {
    distance.is_some_and(|d| d.is_finite() && d >= 0.0 && d <= range)
}

fn outline_color(color: Color32) -> Color32 {
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    if u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114 >= 128000 {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

fn outlined(ui: &egui::Ui, rect: Rect, text: &str, color: Color32, right: bool) {
    let mut job = egui::epaint::text::LayoutJob::simple(
        text.to_owned(),
        egui::FontId::proportional(12.0),
        color,
        rect.width(),
    );
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let pos = egui::pos2(
        if right {
            rect.right() - galley.size().x
        } else {
            rect.left()
        },
        rect.center().y - galley.size().y * 0.5,
    );
    let outline = outline_color(color);
    let [r, g, b, _] = outline.to_srgba_unmultiplied();
    for (radius, alpha) in [(1.5, 38), (0.75, 145)] {
        for step in 0..8 {
            let offset = egui::Vec2::angled(step as f32 * std::f32::consts::TAU / 8.0) * radius;
            ui.painter().galley_with_override_text_color(
                pos + offset,
                galley.clone(),
                Color32::from_rgba_unmultiplied(r, g, b, alpha),
            );
        }
    }
    ui.painter().galley(pos, galley, color);
}

/// Returns a changed range; saving waits until the slider is released.
pub(crate) fn show(
    ctx: &egui::Context,
    p: &Palette,
    world: &World,
    radar: &Radar,
    settings: &super::people::RadarSettings,
    map: Rect,
    range: &mut f32,
) -> bool {
    if world.rlva.has("showminimap") {
        return false;
    }
    let work = super::layout::work_area(ctx);
    let width = map.width().max(160.0).min(work.width());
    let pos = egui::pos2(
        map.left()
            .clamp(work.left(), (work.right() - width).max(work.left())),
        map.bottom() + 5.0,
    );
    let available = (work.bottom() - pos.y - 8.0).min(230.0);
    if available < 64.0 {
        return false;
    }
    let ranges = crate::world::radar::chat_ranges();
    let max_range = ranges.shout.max(1.0);
    *range = if range.is_finite() {
        range.clamp(0.0, max_range)
    } else {
        max_range
    };
    let mut save = false;
    egui::Area::new(egui::Id::unique("twilight-nearby"))
        .fixed_pos(pos)
        .movable(false)
        .show(ctx, |ui| {
            ui.set_width(width);
            let (header, _) = ui.allocate_exact_size(egui::vec2(width, 20.0), egui::Sense::hover());
            outlined(
                ui,
                header,
                aurora_i18n::tr!("common-nearby-people"),
                p.ink,
                false,
            );
            if world.rlva.has("shownearby") {
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(width, 32.0), egui::Sense::hover());
                outlined(
                    ui,
                    rect,
                    aurora_i18n::tr!("rlva-blocked-nearby"),
                    p.ink,
                    false,
                );
                return;
            }
            let response = ui.add_sized(
                [width, 18.0],
                egui::Slider::new(range, 0.0..=max_range).show_value(false),
            );
            save = response.drag_stopped() || (response.changed() && !response.dragged());
            let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 18.0), egui::Sense::hover());
            let label = aurora_i18n::tr!(
                "twilight-nearby-range",
                distance = aurora_i18n::integer(range.round() as i64)
            );
            outlined(ui, rect, &label, p.ink, false);
            let labels = [
                (0.0, "0".to_owned()),
                (
                    ranges.whisper,
                    aurora_i18n::tr!("ui-chat-volume-whisper").to_owned(),
                ),
                (
                    ranges.say,
                    aurora_i18n::tr!("ui-chat-volume-say").to_owned(),
                ),
                (
                    ranges.shout,
                    aurora_i18n::tr!("ui-chat-volume-shout").to_owned(),
                ),
            ];
            response.on_hover_text(
                labels
                    .iter()
                    .map(|(d, name)| {
                        format!("{name}: {} m", aurora_i18n::integer(d.round() as i64))
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
            let (marks, _) = ui.allocate_exact_size(egui::vec2(width, 16.0), egui::Sense::hover());
            // Threshold markers use native region chat ranges; whisper/chat
            // ticks remain close together rather than implying equal distances.
            for d in [ranges.whisper, ranges.say] {
                let x = marks.left() + width * (d / max_range).clamp(0.0, 1.0);
                ui.painter().line_segment(
                    [egui::pos2(x, marks.top()), egui::pos2(x, marks.top() + 3.0)],
                    egui::Stroke::new(1.0, p.ink),
                );
            }
            outlined(
                ui,
                marks,
                aurora_i18n::tr!("ui-chat-volume-whisper"),
                p.ink,
                false,
            );
            outlined(
                ui,
                marks,
                aurora_i18n::tr!("ui-chat-volume-shout"),
                p.ink,
                true,
            );
            let mut entries: Vec<_> = radar
                .entries()
                .filter(|e| {
                    e.id != world.agent_id
                        && !e.left_behind
                        && in_range(e.range, *range)
                        && (settings.show_muted || !world.mutes.is_muted_id(&e.id))
                        && (!settings.limit_range || e.range.is_some_and(|d| d <= settings.range))
                })
                .collect();
            entries.sort_by(|a, b| {
                a.range
                    .unwrap_or(f32::INFINITY)
                    .total_cmp(&b.range.unwrap_or(f32::INFINITY))
                    .then_with(|| a.id.cmp(&b.id))
            });
            egui::ScrollArea::vertical()
                .max_height((available - 90.0).max(20.0))
                .show(ui, |ui| {
                    if entries.is_empty() {
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(width, 20.0), egui::Sense::hover());
                        outlined(ui, rect, aurora_i18n::tr!("radar-empty"), p.ink, false);
                    }
                    for entry in entries {
                        let name =
                            super::people::radar_name(world, &entry.id, settings.name_format);
                        let distance = aurora_i18n::tr!(
                            "ui-waypoint-distance",
                            distance = aurora_i18n::integer(entry.range.unwrap().round() as i64)
                        );
                        let (rect, response) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), 20.0),
                            egui::Sense::hover(),
                        );
                        let distance_width = ui
                            .painter()
                            .layout_no_wrap(
                                distance.to_owned(),
                                egui::FontId::proportional(12.0),
                                p.ink,
                            )
                            .size()
                            .x;
                        let split = (rect.right() - distance_width - 8.0).max(rect.left() + 12.0);
                        outlined(
                            ui,
                            Rect::from_min_max(rect.min, egui::pos2(split, rect.bottom())),
                            &name,
                            p.ink,
                            false,
                        );
                        outlined(
                            ui,
                            Rect::from_min_max(egui::pos2(split + 8.0, rect.top()), rect.max),
                            &distance,
                            p.ink,
                            true,
                        );
                        response.on_hover_text(name);
                    }
                });
        });
    save
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn range_filters_without_guessing_unknown_altitudes() {
        for (distance, range, shown) in [
            (Some(9.0), 10.0, true),
            (Some(11.0), 10.0, false),
            (Some(50.0), 100.0, true),
            (Some(1.0), 0.0, false),
            (None, 100.0, false),
            (Some(f32::NAN), 100.0, false),
        ] {
            assert_eq!(in_range(distance, range), shown);
        }
    }
    #[test]
    fn text_outline_contrasts_with_light_and_dark_theme_ink() {
        assert_eq!(outline_color(Color32::WHITE), Color32::BLACK);
        assert_eq!(outline_color(Color32::BLACK), Color32::WHITE);
    }
}
