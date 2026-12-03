//! Circular minimap clipping and a rotating engraved compass bezel.
use crate::theme::Palette;
use egui::{
    Color32, Pos2, Rect, Shape, Vec2,
    epaint::{Mesh, Vertex},
};
use std::f32::consts::{PI, TAU};

fn direction(center: Pos2, radius: f32, angle: f32) -> Pos2 {
    center + Vec2::new(angle.cos(), -angle.sin()) * radius
}

pub(crate) fn contains(rect: Rect, point: Pos2) -> bool {
    point.distance_sq(rect.center()) <= (rect.width().min(rect.height()) * 0.5).powi(2)
}

pub(crate) fn ring(painter: &egui::Painter, p: &Palette, rect: Rect, rotation: f32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.5;
    if r < 20.0 {
        return;
    }
    super::ui_raster::bezel(painter, p, rect, rotation);
    for (label, angle, north) in [
        (aurora_i18n::tr!("map-dir-n"), PI * 0.5, true),
        (aurora_i18n::tr!("map-dir-e"), 0.0, false),
        (aurora_i18n::tr!("map-dir-s"), PI * 1.5, false),
        (aurora_i18n::tr!("map-dir-w"), PI, false),
    ] {
        let at = direction(c, r - 10.0, angle + rotation);
        painter.text(
            at + egui::vec2(0.0, 1.0),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(11.0),
            Color32::BLACK,
        );
        painter.text(
            at,
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(11.0),
            if north { p.amber } else { p.ink },
        );
    }
}

/// Clip the map's own paint range only. Tooltips and context menus stay
/// ordinary UI layers. Native UVs/colours are interpolated at the rim.
pub(crate) fn clip(
    painter: &egui::Painter,
    start: egui::layers::ShapeIdx,
    end: egui::layers::ShapeIdx,
    rect: Rect,
) {
    let ctx = painter.ctx();
    let layer = painter.layer_id();
    let shapes = ctx.graphics(|g| {
        g.get(layer)
            .map(|list| {
                list.all_entries()
                    .skip(start.0)
                    .take(end.0 - start.0)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    });
    let meshes = ctx
        .tessellate(shapes, ctx.pixels_per_point())
        .into_iter()
        .filter_map(|p| match p.primitive {
            egui::epaint::Primitive::Mesh(mesh) => Some(Shape::mesh(clip_mesh(
                &mesh,
                rect.center(),
                rect.width().min(rect.height()) * 0.5,
            ))),
            _ => None,
        })
        .collect();
    ctx.graphics_mut(|g| {
        let Some(list) = g.get_mut(layer) else { return };
        for i in start.0..end.0 {
            list.reset_shape(egui::layers::ShapeIdx(i));
        }
        list.set(start, painter.clip_rect(), Shape::Vec(meshes));
    });
}

fn interpolate(a: Vertex, b: Vertex, t: f32) -> Vertex {
    let ca = a.color.to_array();
    let cb = b.color.to_array();
    let mut color = [0u8; 4];
    for i in 0..4 {
        color[i] = (f32::from(ca[i]) + (f32::from(cb[i]) - f32::from(ca[i])) * t)
            .round()
            .clamp(0.0, 255.0) as u8;
    }
    Vertex {
        pos: a.pos + (b.pos - a.pos) * t,
        uv: a.uv + (b.uv - a.uv) * t,
        color: Color32::from_rgba_premultiplied(color[0], color[1], color[2], color[3]),
    }
}

fn clip_mesh(mesh: &Mesh, center: Pos2, radius: f32) -> Mesh {
    let mut out = Mesh::with_texture(mesh.texture_id);
    const EDGES: usize = 64;
    let inset = radius * (PI / EDGES as f32).cos();
    let normals: Vec<_> = (0..EDGES)
        .map(|i| Vec2::angled(i as f32 * TAU / EDGES as f32))
        .collect();
    for tri in mesh.indices.chunks_exact(3) {
        let mut poly: Vec<_> = tri.iter().map(|&i| mesh.vertices[i as usize]).collect();
        let bounds = Rect::from_points(&poly.iter().map(|v| v.pos).collect::<Vec<_>>());
        if bounds.clamp(center).distance_sq(center) > radius * radius {
            continue;
        }
        if !poly
            .iter()
            .all(|v| v.pos.distance_sq(center) <= inset * inset)
        {
            for normal in &normals {
                if poly.is_empty() {
                    break;
                }
                let mut next = Vec::with_capacity(poly.len() + 1);
                let mut a = *poly.last().unwrap();
                let mut da = (a.pos - center).dot(*normal) - inset;
                for &b in &poly {
                    let db = (b.pos - center).dot(*normal) - inset;
                    if (da <= 0.0) != (db <= 0.0) {
                        next.push(interpolate(a, b, (da / (da - db)).clamp(0.0, 1.0)));
                    }
                    if db <= 0.0 {
                        next.push(b);
                    }
                    a = b;
                    da = db;
                }
                poly = next;
            }
        }
        if poly.len() < 3 {
            continue;
        }
        let base = out.vertices.len() as u32;
        out.vertices.extend(&poly);
        for i in 1..poly.len() - 1 {
            out.add_triangle(base, base + i as u32, base + i as u32 + 1);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn north_turns_with_the_map_and_corners_are_not_click_targets() {
        let c = egui::pos2(100.0, 100.0);
        let rect = Rect::from_center_size(c, Vec2::splat(200.0));
        assert!(direction(c, 90.0, PI * 0.5).distance(egui::pos2(100.0, 10.0)) < 0.001);
        assert!(direction(c, 90.0, PI * 0.5 + PI * 0.5).distance(egui::pos2(10.0, 100.0)) < 0.001);
        assert!(contains(rect, c));
        assert!(!contains(rect, rect.min));
    }
    #[test]
    fn circular_clip_preserves_texture_and_interpolates_uv_without_square_corners() {
        let mut mesh = Mesh::with_texture(egui::TextureId::Managed(7));
        mesh.add_rect_with_uv(
            Rect::from_min_max(Pos2::ZERO, egui::pos2(200.0, 200.0)),
            Rect::from_min_max(Pos2::ZERO, egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        let out = clip_mesh(&mesh, egui::pos2(100.0, 100.0), 80.0);
        assert_eq!(out.texture_id, mesh.texture_id);
        assert!(out.indices.len() > 12);
        for v in &out.vertices {
            assert!(v.pos.distance(egui::pos2(100.0, 100.0)) <= 80.001);
            assert!(
                (v.uv.x - v.pos.x / 200.0).abs() < 0.0001
                    && (v.uv.y - v.pos.y / 200.0).abs() < 0.0001
            );
            assert_eq!(v.color, Color32::WHITE);
        }
        let area: f32 = out
            .indices
            .chunks_exact(3)
            .map(|t| {
                let a = out.vertices[t[0] as usize].pos;
                let b = out.vertices[t[1] as usize].pos;
                let c = out.vertices[t[2] as usize].pos;
                ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)).abs() * 0.5
            })
            .sum();
        assert!((area - PI * 80.0 * 80.0).abs() / (PI * 80.0 * 80.0) < 0.003);
    }
}
