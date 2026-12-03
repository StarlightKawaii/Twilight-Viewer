//! Cached marble in the chosen surface colours; no external artwork.
use crate::theme::Palette;
use egui::{Color32, Id, Rect, Shape, TextureHandle, Vec2};

#[derive(Clone)]
struct Marble {
    colors: [Color32; 3],
    textures: [TextureHandle; 3],
}

fn marble(ctx: &egui::Context, p: &Palette) -> Marble {
    let key = Id::unique("twilight-panel-marble");
    let colors = [p.panel, p.bar, p.raised].map(|c| {
        let [r, g, b, _] = c.to_srgba_unmultiplied();
        Color32::from_rgb(r, g, b)
    });
    if let Some(cached) = ctx
        .data(|d| d.get_temp::<Marble>(key))
        .filter(|m| m.colors == colors)
    {
        return cached;
    }
    let textures = colors.map(|base| {
        ctx.load_texture(
            "Twilight soft marble",
            marble_pixels(base),
            egui::TextureOptions::LINEAR_REPEAT,
        )
    });
    let result = Marble { colors, textures };
    ctx.data_mut(|d| d.insert_temp(key, result.clone()));
    result
}

// A periodic value field, sampled into a raster tile once. Integer lattice
// periods make values and slopes agree at the two opposite edges. Warping
// the coordinates by another periodic field preserves that property.
fn stone_noise(u: f32, v: f32, nx: i32, ny: i32, seed: u32) -> f32 {
    let x = u * nx as f32;
    let y = v * ny as f32;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let smooth = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let tx = smooth(x - x.floor());
    let ty = smooth(y - y.floor());
    let sample = |i: i32, j: i32| {
        let mut h = (i.rem_euclid(nx) as u32).wrapping_mul(0x9e3779b9)
            ^ (j.rem_euclid(ny) as u32).wrapping_mul(0x85ebca6b)
            ^ seed;
        h ^= h >> 16;
        h = h.wrapping_mul(0x7feb352d);
        h ^= h >> 15;
        h = h.wrapping_mul(0x846ca68b);
        h ^= h >> 16;
        (h & 0xffff) as f32 / 32767.5 - 1.0
    };
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    lerp(
        lerp(sample(ix, iy), sample(ix + 1, iy), tx),
        lerp(sample(ix, iy + 1), sample(ix + 1, iy + 1), tx),
        ty,
    )
}

fn stone_at(u: f32, v: f32) -> [f32; 2] {
    let x = u + 0.17 * stone_noise(u, v, 3, 2, 19) + 0.035 * stone_noise(u, v, 9, 7, 73);
    let y = v + 0.22 * stone_noise(u, v, 2, 3, 37) + 0.04 * stone_noise(u, v, 6, 9, 91);
    let mut cloud = 0.0;
    for (nx, ny, weight, seed) in [
        (3, 2, 0.60, 131),
        (7, 5, 0.27, 277),
        (16, 12, 0.12, 389),
        (37, 23, 0.06, 503),
        (83, 59, 0.025, 617),
    ] {
        cloud += weight * stone_noise(x, y, nx, ny, seed);
    }
    // Hairline wisps have no offset bright lip or relief shading. A soft
    // mask breaks them into sparse natural fragments, rather than bands.
    let strand = stone_noise(x, y, 4, 3, 809)
        + 0.26 * stone_noise(x, y, 13, 9, 947)
        + 0.055 * stone_noise(x, y, 41, 27, 1061);
    let mask = ((stone_noise(x, y, 5, 4, 1193) - 0.12) * 2.1).clamp(0.0, 1.0);
    let vein = (1.0 - strand.abs() * 95.0).clamp(0.0, 1.0) * mask * 0.65;
    [(cloud * 1.25).clamp(-1.0, 1.0), vein]
}

fn marble_pixels(base: Color32) -> egui::ColorImage {
    const SIDE: usize = 512;
    // Shape is independent of colour. Theme changes only recolour the
    // cached raster field; they do not repeat the multi-scale noise work.
    static FIELD: std::sync::OnceLock<Vec<[f32; 2]>> = std::sync::OnceLock::new();
    let field = FIELD.get_or_init(|| {
        (0..SIDE)
            .flat_map(|y| {
                (0..SIDE).map(move |x| {
                    stone_at(
                        (x as f32 + 0.5) / SIDE as f32,
                        (y as f32 + 0.5) / SIDE as f32,
                    )
                })
            })
            .collect()
    });
    let [r, g, b, _] = base.to_srgba_unmultiplied();
    let pixels = field
        .iter()
        .map(|&[cloud, vein]| {
            let rgb = [r, g, b].map(|c| {
                let c = f32::from(c);
                (c * 0.98 + (255.0 - c) * 0.008 + cloud * (c * 0.055 + (255.0 - c) * 0.035)
                    - vein * (c * 0.10 + (255.0 - c) * 0.025))
                    .round()
                    .clamp(0.0, 255.0) as u8
            });
            Color32::from_rgb(rgb[0], rgb[1], rgb[2])
        })
        .collect();
    egui::ColorImage::new([SIDE, SIDE], pixels)
}

/// Include root panels (toolbars), as well as windows. Applied after fading.
pub(crate) fn paint(ctx: &egui::Context, p: &Palette) {
    let marble = marble(ctx, p);
    let mut layers: Vec<_> = ctx
        .memory(|m| m.areas().visible_layer_ids())
        .into_iter()
        .collect();
    let background = egui::LayerId::background();
    if !layers.contains(&background) {
        layers.push(background);
    }
    ctx.graphics_mut(|graphics| {
        for layer in layers {
            let Some(list) = graphics.get_mut(layer) else {
                continue;
            };
            for i in 0..list.next_idx().0 {
                list.mutate_shape(egui::layers::ShapeIdx(i), |entry| {
                    decorate(&mut entry.shape, &marble)
                });
            }
        }
    });
}

fn decorate(shape: &mut Shape, marble: &Marble) {
    match shape {
        Shape::Vec(shapes) => {
            for shape in shapes {
                decorate(shape, marble);
            }
        }
        Shape::Rect(face)
            if face.brush.is_none() && face.rect.width() >= 80.0 && face.rect.height() >= 20.0 =>
        {
            let Some(which) = marble
                .colors
                .iter()
                .position(|&c| super::surface_opacity::same_colour(face.fill, c))
            else {
                return;
            };
            // Square toolbar strips count too. The opaque tile uses the
            // original face alpha once, keeping the existing slider/fades.
            let alpha = face.fill.a();
            let base = marble.colors[which];
            face.fill = Color32::from_white_alpha(alpha);
            let uv = Rect::from_min_size(egui::Pos2::ZERO, face.rect.size() / Vec2::splat(480.0));
            *face = face.clone().with_texture(marble.textures[which].id(), uv);
            if face.rect.height() >= 32.0 && face.rect.width() >= 120.0 {
                let etched = face.rect.shrink(3.0);
                let rounding = face.corner_radius;
                let face = Shape::Rect(face.clone());
                let dark = Color32::from_black_alpha((f32::from(alpha) * 0.35).round() as u8);
                let [r, g, b, _] = base.to_srgba_unmultiplied();
                let light = |c: u8| c.saturating_add(38);
                let light = Color32::from_rgba_unmultiplied(
                    light(r),
                    light(g),
                    light(b),
                    (f32::from(alpha) * 0.55).round() as u8,
                );
                *shape = Shape::Vec(vec![
                    face,
                    Shape::rect_stroke(
                        etched,
                        rounding,
                        egui::Stroke::new(1.0, dark),
                        egui::StrokeKind::Inside,
                    ),
                    Shape::rect_stroke(
                        etched.shrink(1.0),
                        rounding,
                        egui::Stroke::new(0.5, light),
                        egui::StrokeKind::Inside,
                    ),
                ]);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn palette() -> Palette {
        crate::theme::Theme::default().palette()
    }
    fn first_face(shape: &Shape) -> &egui::epaint::RectShape {
        match shape {
            Shape::Rect(r) => r,
            Shape::Vec(v) => first_face(&v[0]),
            _ => panic!("surface face"),
        }
    }
    #[test]
    fn marble_keeps_geometry_alpha_and_includes_square_toolbars() {
        let ctx = egui::Context::default();
        let p = palette();
        let m = marble(&ctx, &p);
        for (size, rounding, base) in [
            (egui::vec2(480.0, 320.0), 12, p.panel),
            (egui::vec2(1600.0, 24.0), 0, p.bar),
            (egui::vec2(100.0, 26.0), 6, p.raised),
        ] {
            let rect = Rect::from_min_size(egui::Pos2::ZERO, size);
            let fill = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), 128);
            let mut shape = Shape::rect_filled(rect, rounding, fill);
            decorate(&mut shape, &m);
            let face = first_face(&shape);
            assert_eq!(face.rect, rect);
            assert_eq!(face.corner_radius.nw, rounding);
            assert_eq!(face.fill.a(), 128);
            assert!(face.brush.is_some());
        }
    }
    #[test]
    fn transparent_faces_content_and_small_controls_are_unchanged() {
        let ctx = egui::Context::default();
        let p = palette();
        let m = marble(&ctx, &p);
        for (size, fill) in [
            (egui::vec2(400.0, 200.0), Color32::TRANSPARENT),
            (egui::vec2(400.0, 200.0), Color32::RED),
            (egui::vec2(40.0, 20.0), p.panel),
        ] {
            let mut shape =
                Shape::rect_filled(Rect::from_min_size(egui::Pos2::ZERO, size), 12, fill);
            decorate(&mut shape, &m);
            let face = first_face(&shape);
            assert!(face.brush.is_none());
            assert_eq!(face.fill, fill);
        }
    }
    #[test]
    fn marble_is_cached_and_follows_any_surface_colour() {
        let ctx = egui::Context::default();
        let mut p = palette();
        let a = marble(&ctx, &p);
        let b = marble(&ctx, &p);
        assert_eq!(a.textures[0].id(), b.textures[0].id());
        p.panel = Color32::from_rgb(170, 40, 60);
        p.bar = Color32::from_rgb(40, 130, 80);
        let c = marble(&ctx, &p);
        assert_ne!(a.textures[0].id(), c.textures[0].id());
        assert_eq!(c.colors, [p.panel, p.bar, p.raised]);
        for base in [p.panel, p.bar, Color32::BLACK, Color32::WHITE] {
            let image = marble_pixels(base);
            assert!(image.pixels.iter().all(|c| c.a() == 255));
            assert!(
                image.pixels.iter().any(|c| *c != image.pixels[0]),
                "veining even at colour extremes"
            );
        }
    }
    #[test]
    fn root_panel_backgrounds_really_get_the_texture_after_layout() {
        let ctx = egui::Context::default();
        let p = palette();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::Panel::top("toolbar")
                .exact_size(24.0)
                .frame(egui::Frame::NONE.fill(p.bar))
                .show(ui, |ui| {
                    ui.label("Explore");
                });
            paint(ui.ctx(), &p);
        });
        output.textures_delta.clear();
        assert!(output.shapes.iter().any(|s| match &s.shape {
            Shape::Rect(r) => r.rect.width() >= 80.0 && r.brush.is_some(),
            _ => false,
        }));
    }
    #[test]
    fn stone_wraps_in_both_axes_without_a_value_or_slope_seam() {
        for i in 0..128 {
            let t = i as f32 / 128.0;
            for (a, b) in [
                (stone_at(0.0, t), stone_at(1.0, t)),
                (stone_at(t, 0.0), stone_at(t, 1.0)),
            ] {
                for k in 0..2 {
                    assert!((a[k] - b[k]).abs() < 0.001, "periodic field");
                }
            }
            let e = 1.0 / 65536.0;
            for (a, b, c) in [
                (stone_at(1.0 - e, t), stone_at(0.0, t), stone_at(e, t)),
                (stone_at(t, 1.0 - e), stone_at(t, 0.0), stone_at(t, e)),
            ] {
                for k in 0..2 {
                    assert!(((b[k] - a[k]) - (c[k] - b[k])).abs() < 0.001, "smooth wrap");
                }
            }
        }
    }
}
