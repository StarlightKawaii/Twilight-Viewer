//! Resolve safety records from supplied object data in small frame slices.
use super::*;
impl App {
    pub(super) fn twilight_update_safety_links(&mut self, ctx: &egui::Context) {
        use crate::{asset_safety::Kind, blocked_lookup::Scan};
        let wanted: HashSet<_> = self
            .twilight_safety_records
            .iter()
            .filter(|r| r.objects.is_empty())
            .map(|r| (r.kind, uuid::Uuid::from_u128(r.id)))
            .collect();
        if wanted.is_empty() {
            return;
        }
        let idle = egui::Id::unique("twilight-block-link-idle");
        if ctx
            .data(|d| d.get_temp::<Instant>(idle))
            .is_some_and(|at| at.elapsed() < Duration::from_secs(1))
        {
            return;
        }
        let textures = wanted.iter().any(|(kind, _)| *kind == Kind::Texture);
        let key = egui::Id::unique("twilight-block-link-scan");
        let mut scan = ctx.data(|d| d.get_temp::<Scan>(key)).unwrap_or_default();
        let started = Instant::now();
        let total = self.world.objects.twilight_slot_count();
        let mut found = std::collections::HashMap::<_, Vec<uuid::Uuid>>::new();
        for n in 0..total.min(1024) {
            if n.is_multiple_of(16) && started.elapsed() >= Duration::from_millis(2) {
                break;
            }
            let Some(index) = scan.step(total) else {
                break;
            };
            if index + 1 == total {
                ctx.data_mut(|d| d.insert_temp(idle, Instant::now()));
            }
            let Some(object) = self
                .world
                .objects
                .get(index)
                .filter(|_| !self.world.concealed(index))
            else {
                continue;
            };
            let mut add = |kind, asset| {
                if !wanted.contains(&(kind, asset)) {
                    return;
                }
                let ids = found.entry((kind, asset)).or_default();
                if ids.len() < 16 && !ids.contains(&object.full_id) {
                    ids.push(object.full_id);
                }
            };
            if object.visual_volume().is_mesh() {
                if let Some(sculpt) = object.visual_volume().sculpt {
                    add(Kind::Mesh, sculpt.texture);
                }
            }
            if textures {
                // Diffuse TE data exists before the texture/mesh reaches the GPU.
                for face in 0..aurora_prim::te::MAX_TES {
                    add(Kind::Texture, object.visual_texture_face(face).texture);
                }
                for texture in &object.render.textures {
                    add(Kind::Texture, *texture);
                }
                if let Some(gpu) = self.scene.gpu.get(index) {
                    for texture in &gpu.tex_ids {
                        add(Kind::Texture, *texture);
                    }
                    for face in &gpu.faces {
                        add(Kind::Texture, face.tex_id);
                        for texture in face.aux_tex {
                            add(Kind::Texture, texture);
                        }
                    }
                }
            }
        }
        for record in &mut self.twilight_safety_records {
            if record.objects.is_empty() {
                if let Some(ids) = found.remove(&(record.kind, uuid::Uuid::from_u128(record.id))) {
                    record.objects = ids;
                }
            }
        }
        ctx.data_mut(|d| d.insert_temp(key, scan));
        // Continue the bounded search while the details window is open.
        if self
            .twilight_safety_records
            .iter()
            .any(|r| r.objects.is_empty())
        {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
    }
}
