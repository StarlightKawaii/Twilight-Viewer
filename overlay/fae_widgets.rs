//! Twilight artwork with fixed-shape corners and end caps. Native controls
//! retain their keyboard focus, labels, tooltips and accessibility behavior.
use crate::theme::Palette;
use egui::{Color32, Id, Pos2, Rect, Vec2};

#[derive(Clone)]
struct Art {
    texture: egui::TextureHandle,
    bounds: Rect,
    pixels: Vec2,
}
fn art(ctx: &egui::Context, kind: u8) -> Option<Art> {
    let key = Id::unique(("twilight-fae-texture", kind));
    let cached = ctx.data(|d| d.get_temp::<Art>(key));
    cached.or_else(|| {
        let bytes: &[u8] = if kind == 0 {
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/branding/twilight-fae-button.png"
            ))
        } else {
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/branding/twilight-fae-frame.png"
            ))
        };
        let image = image::load_from_memory(bytes).ok()?.to_rgba8();
        let (w, h) = image.dimensions();
        let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
        for (x, y, pixel) in image.enumerate_pixels() {
            if pixel[3] > 100 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        let bounds = Rect::from_min_max(
            egui::pos2(x0 as f32 / w as f32, y0 as f32 / h as f32),
            egui::pos2(x1 as f32 / w as f32, y1 as f32 / h as f32),
        );
        // Never call a Context API while holding Context::data[_mut].
        let texture = ctx.load_texture(
            format!("Twilight fae artwork {kind}"),
            egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], image.as_raw()),
            egui::TextureOptions::LINEAR,
        );
        let value = Art {
            texture,
            bounds,
            pixels: Vec2::new((x1 - x0) as f32, (y1 - y0) as f32),
        };
        ctx.data_mut(|d| d.insert_temp(key, value.clone()));
        Some(value)
    })
}
fn patch(mesh: &mut egui::Mesh, art: &Art, dest: Rect, uv: Rect, tint: Color32) {
    if !dest.is_positive() {
        return;
    }
    let source = Rect::from_min_max(
        art.bounds.min + uv.min.to_vec2() * art.bounds.size(),
        art.bounds.min + uv.max.to_vec2() * art.bounds.size(),
    );
    mesh.add_rect_with_uv(dest, source, tint);
}
pub(crate) fn button(
    ui: &mut egui::Ui,
    p: &Palette,
    label: &str,
    size: Vec2,
    selected: bool,
) -> egui::Response {
    let texture = art(ui.ctx(), 0);
    let slot = ui.painter().add(egui::Shape::Noop);
    let text = egui::RichText::new(label).color(p.ink);
    let text = if selected { text.strong() } else { text };
    let response = ui.add_sized(
        size,
        egui::Button::new(text)
            .selected(selected)
            .fill(Color32::TRANSPARENT)
            .stroke(egui::Stroke::NONE)
            .corner_radius(14),
    );
    if let Some(texture) = texture {
        let rect = response.rect;
        let cap =
            (rect.height() * texture.pixels.x * 0.22 / texture.pixels.y).min(rect.width() * 0.4);
        let x = [
            rect.left(),
            rect.left() + cap,
            rect.right() - cap,
            rect.right(),
        ];
        let u = [0.0, 0.22, 0.78, 1.0];
        let mut mesh = egui::Mesh::with_texture(texture.texture.id());
        let alpha = if !response.enabled() {
            100
        } else if selected || response.hovered() || response.has_focus() {
            255
        } else {
            215
        };
        for i in 0..3 {
            patch(
                &mut mesh,
                &texture,
                Rect::from_min_max(
                    Pos2::new(x[i], rect.top()),
                    Pos2::new(x[i + 1], rect.bottom()),
                ),
                Rect::from_min_max(Pos2::new(u[i], 0.0), Pos2::new(u[i + 1], 1.0)),
                Color32::from_white_alpha(alpha),
            );
        }
        ui.painter().set(slot, egui::Shape::mesh(mesh));
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.shrink(2.0),
            14,
            egui::Stroke::new(1.5, p.amber),
            egui::StrokeKind::Inside,
        );
    }
    response
}
pub(crate) fn surface(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.panel)
        .corner_radius(18)
        .stroke(egui::Stroke::new(1.0, p.violet_light.gamma_multiply(0.7)))
        .inner_margin(22)
        .shadow(egui::Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: Color32::from_black_alpha(150),
        })
}
/// Keep the standard action button's focus, keyboard and disabled behavior,
/// decorating its face with the same artwork as the rest of Twilight.
pub(crate) fn action_button(
    ui: &mut egui::Ui,
    p: &Palette,
    icon: &str,
    label: &str,
    kind: super::widgets::ActionKind,
    size: Vec2,
) -> egui::Response {
    let texture = art(ui.ctx(), 0);
    let slot = ui.painter().add(egui::Shape::Noop);
    let mut ink = *p;
    if matches!(kind, super::widgets::ActionKind::Danger) {
        ink.navy = p.ink;
    }
    let response = super::widgets::action_button(ui, &ink, icon, label, kind, size);
    let Some(texture) = texture else {
        return response;
    };
    // The native action button paints its face first, followed by its label
    // and focus ring. Keep those and its original interaction response.
    ui.ctx().graphics_mut(|graphics| {
        if let Some(list) = graphics.get_mut(response.layer_id) {
            list.mutate_shape(egui::layers::ShapeIdx(slot.0 + 1), |shape| {
                if let egui::Shape::Rect(face) = &mut shape.shape
                    && face.rect == response.rect
                {
                    face.fill = Color32::TRANSPARENT;
                }
            });
        }
    });
    let rect = response.rect;
    let cap = (rect.height() * texture.pixels.x * 0.22 / texture.pixels.y).min(rect.width() * 0.4);
    let x = [
        rect.left(),
        rect.left() + cap,
        rect.right() - cap,
        rect.right(),
    ];
    let u = [0.0, 0.22, 0.78, 1.0];
    let alpha = if !response.enabled() {
        100
    } else if response.hovered()
        || response.has_focus()
        || matches!(kind, super::widgets::ActionKind::Danger)
    {
        255
    } else {
        215
    };
    let mut mesh = egui::Mesh::with_texture(texture.texture.id());
    for i in 0..3 {
        patch(
            &mut mesh,
            &texture,
            Rect::from_min_max(
                Pos2::new(x[i], rect.top()),
                Pos2::new(x[i + 1], rect.bottom()),
            ),
            Rect::from_min_max(Pos2::new(u[i], 0.0), Pos2::new(u[i + 1], 1.0)),
            Color32::from_white_alpha(alpha),
        );
    }
    ui.painter().set(slot, egui::Shape::mesh(mesh));
    response
}
pub(crate) fn border(ctx: &egui::Context, layer: egui::LayerId, rect: Rect) {
    border_with_opacity(ctx, layer, rect, 1.0);
}
pub(crate) fn border_with_opacity(
    ctx: &egui::Context,
    layer: egui::LayerId,
    rect: Rect,
    opacity: f32,
) {
    let Some(texture) = art(ctx, 1) else {
        return;
    };
    let corner = 38.0f32.min(rect.width() * 0.15).min(rect.height() * 0.18);
    let top = corner * texture.pixels.y * 0.22 / (texture.pixels.x * 0.20);
    let gem = corner * 0.5;
    let x = [
        rect.left(),
        rect.left() + corner,
        rect.center().x - gem * 0.5,
        rect.center().x + gem * 0.5,
        rect.right() - corner,
        rect.right(),
    ];
    let y = [
        rect.top(),
        rect.top() + top,
        rect.bottom() - top,
        rect.bottom(),
    ];
    let u = [0.0, 0.20, 0.45, 0.55, 0.80, 1.0];
    let v = [0.0, 0.22, 0.78, 1.0];
    let mut mesh = egui::Mesh::with_texture(texture.texture.id());
    // Five columns keep the top-center gem at its original aspect as well
    // as the four corners. Only plain border stretches between ornaments.
    for j in 0..3 {
        for i in 0..5 {
            patch(
                &mut mesh,
                &texture,
                Rect::from_min_max(Pos2::new(x[i], y[j]), Pos2::new(x[i + 1], y[j + 1])),
                Rect::from_min_max(Pos2::new(u[i], v[j]), Pos2::new(u[i + 1], v[j + 1])),
                Color32::WHITE.gamma_multiply(opacity),
            );
        }
    }
    ctx.layer_painter(layer)
        .with_clip_rect(rect.expand(2.0))
        .add(egui::Shape::mesh(mesh));
}
