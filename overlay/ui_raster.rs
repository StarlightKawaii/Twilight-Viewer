//! Cached, density-aware raster decorations generated without artwork files.
use crate::theme::Palette;
use egui::{Color32, ColorImage, Id, Pos2, Rect, Shape, TextureHandle, Vec2};
#[derive(Clone, PartialEq, Eq)]
struct Spec {
    size: [u32; 3],
    colors: [Color32; 3],
}
#[derive(Clone)]
struct Cached {
    spec: Spec,
    texture: TextureHandle,
}
fn channel(color: Color32, alpha: f32) -> Color32 {
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, (alpha.clamp(0.0, 1.0) * 255.0).round() as u8)
}
fn over(dst: Color32, src: Color32) -> Color32 {
    let a = src.a() as u32;
    let d = dst.to_array();
    let s = src.to_array();
    let c = std::array::from_fn::<_, 4, _>(|i| {
        (u32::from(s[i]) + u32::from(d[i]) * (255 - a) / 255).min(255) as u8
    });
    Color32::from_rgba_premultiplied(c[0], c[1], c[2], c[3])
}
fn bucket(points: f32, ppp: f32) -> usize {
    ((points * ppp).ceil().max(1.0) as usize)
        .next_power_of_two()
        .clamp(128, 1024)
}
fn cached(
    ctx: &egui::Context,
    key: &str,
    spec: Spec,
    make: impl FnOnce() -> ColorImage,
) -> TextureHandle {
    let id = Id::unique(key);
    if let Some(c) = ctx
        .data(|d| d.get_temp::<Cached>(id))
        .filter(|c| c.spec == spec)
    {
        return c.texture;
    }
    let texture = ctx.load_texture(key.to_owned(), make(), egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| {
        d.insert_temp(
            id,
            Cached {
                spec,
                texture: texture.clone(),
            },
        )
    });
    texture
}
fn bezel_pixels(side: usize, diameter: f32, p: &Palette) -> ColorImage {
    let mut pixels = Vec::with_capacity(side * side);
    let r = diameter * 0.5;
    let aa = diameter / side as f32;
    let stroke = |distance: f32, half: f32| ((half + aa * 0.5 - distance) / aa).clamp(0.0, 1.0);
    for y in 0..side {
        for x in 0..side {
            let dx = (x as f32 + 0.5) / side as f32 * diameter - r;
            let dy = (y as f32 + 0.5) / side as f32 * diameter - r;
            let d = dx.hypot(dy);
            let fill = ((d - (r - 18.0)) / aa).clamp(0.0, 1.0) * ((r - d) / aa).clamp(0.0, 1.0);
            let mut color = channel(p.bar, fill);
            for (radius, half, tint, opacity) in [
                (r - 0.75, 0.75, p.amber, 0.8),
                (r - 18.0, 0.5, p.amber, 0.7),
                (r - 16.0, 0.5, Color32::BLACK, 0.7),
            ] {
                color = over(
                    color,
                    channel(tint, stroke((d - radius).abs(), half) * opacity),
                );
            }
            let angle = (-dy).atan2(dx).rem_euclid(std::f32::consts::TAU);
            let n = (angle * 72.0 / std::f32::consts::TAU).round() as u32;
            let at = n as f32 * std::f32::consts::TAU / 72.0;
            let delta = ((angle - at + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI)
                .abs();
            let length = if n % 6 == 0 { 4.0 } else { 2.0 };
            if d >= r - 2.0 - length && d <= r - 2.0 {
                color = over(color, channel(p.amber, stroke(delta * d, 0.35) * 0.65));
            }
            pixels.push(color);
        }
    }
    ColorImage::new([side, side], pixels)
}
/// The image rotates with the map; cardinal font pixels stay upright.
pub(crate) fn bezel(painter: &egui::Painter, p: &Palette, rect: Rect, rotation: f32) {
    let diameter = rect.width().min(rect.height());
    let side = bucket(diameter, painter.ctx().pixels_per_point());
    let spec = Spec {
        size: [side as u32, diameter.to_bits(), 0],
        colors: [p.bar, p.amber, Color32::TRANSPARENT],
    };
    let texture = cached(painter.ctx(), "twilight-raster-compass", spec, || {
        bezel_pixels(side, diameter, p)
    });
    let mut mesh = egui::epaint::Mesh::with_texture(texture.id());
    let (s, c) = rotation.sin_cos();
    let center = rect.center();
    for (pos, uv) in [
        (rect.left_top(), Pos2::ZERO),
        (rect.right_top(), egui::pos2(1.0, 0.0)),
        (rect.right_bottom(), egui::pos2(1.0, 1.0)),
        (rect.left_bottom(), egui::pos2(0.0, 1.0)),
    ] {
        let q = pos - center;
        let pos = center + Vec2::new(q.x * c + q.y * s, -q.x * s + q.y * c);
        mesh.vertices.push(egui::epaint::Vertex {
            pos,
            uv,
            color: Color32::WHITE,
        });
    }
    mesh.indices.extend([0, 1, 2, 0, 2, 3]);
    painter.add(Shape::mesh(mesh));
}
fn glow_pixels(size: [usize; 2], panel: Vec2, p: &Palette) -> ColorImage {
    let margin = 24.0;
    let extent = panel + Vec2::splat(margin * 2.0);
    let radius = 18.0;
    let mut pixels = Vec::with_capacity(size[0] * size[1]);
    for y in 0..size[1] {
        for x in 0..size[0] {
            let point = Vec2::new(
                (x as f32 + 0.5) / size[0] as f32 * extent.x,
                (y as f32 + 0.5) / size[1] as f32 * extent.y,
            ) - extent * 0.5;
            let q = point.abs() - panel * 0.5 + Vec2::splat(radius);
            let distance = q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - radius;
            let glow = if distance > 0.0 {
                (-(distance / 9.0).powi(2)).exp() * 0.42
            } else {
                0.0
            };
            let edge = (1.0 - distance.abs() / 1.5).clamp(0.0, 1.0);
            let mut color = channel(p.violet_light, glow);
            color = over(color, channel(p.amber, edge * 0.9));
            pixels.push(color);
        }
    }
    ColorImage::new(size, pixels)
}
pub(crate) fn glow_shape(ctx: &egui::Context, p: &Palette, rect: Rect, opacity: f32) -> Shape {
    let extent = rect.size() + Vec2::splat(48.0);
    let size = [
        bucket(extent.x, ctx.pixels_per_point()),
        bucket(extent.y, ctx.pixels_per_point()),
    ];
    let spec = Spec {
        size: [
            rect.width().to_bits(),
            rect.height().to_bits(),
            ((size[0] as u32) << 16) | size[1] as u32,
        ],
        colors: [p.amber, p.violet_light, Color32::TRANSPARENT],
    };
    let texture = cached(ctx, "twilight-raster-alert-glow", spec, || {
        glow_pixels(size, rect.size(), p)
    });
    Shape::image(
        texture.id(),
        rect.expand(24.0),
        Rect::from_min_max(Pos2::ZERO, egui::pos2(1.0, 1.0)),
        Color32::from_white_alpha((opacity.clamp(0.0, 1.0) * 255.0).round() as u8),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raster_decorations_have_clear_centres_and_soft_edges() {
        let p = crate::theme::Theme::default().palette();
        let ring = bezel_pixels(256, 220.0, &p);
        assert_eq!(ring.pixels[128 * 256 + 128].a(), 0);
        assert_eq!(ring.pixels[0].a(), 0);
        assert!(ring.pixels.iter().any(|c| c.a() > 240));
        assert!(ring.pixels.iter().any(|c| c.a() > 0 && c.a() < 240));
        let glow = glow_pixels([256, 128], egui::vec2(300.0, 100.0), &p);
        assert_eq!(glow.pixels[64 * 256 + 128].a(), 0);
        assert!(glow.pixels.iter().any(|c| c.a() > 0));
    }
}
