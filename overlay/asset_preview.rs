//! One bounded, read-only inventory selection preview. No rez/wear/export path.
use crate::{
    scene::Scene,
    world::{
        World,
        inventory::{Inventory, actions},
    },
};
use aurora_render::preview::{Material, Model, Part, Vertex};
use glam::Vec3;
use std::{
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};
use uuid::Uuid;
const READY: &str = "twilight-inventory-model";
pub(crate) const MAX_VERTICES: usize = 250_000;
pub(crate) const MAX_INDICES: usize = 750_000;

#[derive(Clone)]
pub(crate) struct Ready {
    pub item: Uuid,
    pub asset: Uuid,
    pub model: Option<Arc<Model>>,
    pub message: &'static str,
}
pub(crate) fn selected(
    inv: &Inventory,
    selected: Option<Uuid>,
) -> Option<&aurora_net::inventory::InvItem> {
    inv.items.get(&actions::original(inv, selected?)?)
}
pub(crate) fn allowed(inv: &Inventory, item: &aurora_net::inventory::InvItem) -> bool {
    inv.can_preview(item.asset_type)
        && (item.asset_type != 49 || actions::held(inv, item) & actions::FULL == actions::FULL)
}
pub(crate) fn ready(ctx: &egui::Context, item: Uuid, asset: Uuid) -> Option<Ready> {
    ctx.data(|d| d.get_temp::<Ready>(egui::Id::unique(READY)))
        .filter(|r| r.item == item && r.asset == asset)
}
pub(crate) fn studio_blocked(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(egui::Id::unique("twilight-asset-studio-blocked")))
        .unwrap_or(false)
}
fn publish(ctx: &egui::Context, record: Ready) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(READY), record));
}

// Keep the preview's uploaded textures bounded, even for a large linked object.
pub(crate) fn limited_image(
    image: Arc<aurora_render::preview::Image>,
) -> Option<Arc<aurora_render::preview::Image>> {
    let [w, h] = image.size;
    let bytes = (w as usize).checked_mul(h as usize)?.checked_mul(4)?;
    if w == 0 || h == 0 || image.rgba.len() != bytes {
        return None;
    }
    let scale = (512.0 / w.max(h) as f32).min(1.0);
    let nw = (w as f32 * scale).max(1.0) as u32;
    let nh = (h as f32 * scale).max(1.0) as u32;
    if [nw, nh] == [w, h] {
        return Some(image);
    }
    let mut rgba = vec![0; nw as usize * nh as usize * 4];
    for y in 0..nh {
        for x in 0..nw {
            let a = ((y as u64 * h as u64 / nh as u64) * w as u64 + x as u64 * w as u64 / nw as u64)
                as usize
                * 4;
            let b = (y as usize * nw as usize + x as usize) * 4;
            rgba[b..b + 4].copy_from_slice(&image.rgba[a..a + 4]);
        }
    }
    Some(Arc::new(aurora_render::preview::Image {
        size: [nw, nh],
        rgba: rgba.into(),
    }))
}

pub(crate) fn fit_parts(parts: Vec<Part>) -> Result<Arc<Model>, &'static str> {
    let vertices = parts
        .iter()
        .fold(0usize, |n, p| n.saturating_add(p.vertices.len()));
    let indices = parts
        .iter()
        .fold(0usize, |n, p| n.saturating_add(p.indices.len()));
    if vertices > MAX_VERTICES || indices > MAX_INDICES {
        return Err("twilight-asset-too-complex");
    }
    let mut textures = std::collections::HashSet::new();
    let mut texture_bytes = 0usize;
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for part in &parts {
        if part.indices.len() % 3 != 0
            || part
                .indices
                .iter()
                .any(|i| *i as usize >= part.vertices.len())
        {
            return Err("twilight-asset-invalid");
        }
        let m = &part.material;
        if m.color
            .iter()
            .chain(&m.emissive)
            .chain([&m.metallic, &m.roughness, &m.alpha_cutoff, &m.normal_scale])
            .chain(m.uv.iter().flatten().flatten())
            .any(|v| !v.is_finite())
        {
            return Err("twilight-asset-invalid");
        }
        if let Some(skin) = &part.skin {
            if skin
                .rest
                .iter()
                .chain(&skin.inverse_bind)
                .any(|m| !m.is_finite())
            {
                return Err("twilight-asset-invalid");
            }
        }
        for image in part.textures.iter().flatten() {
            if textures.insert(Arc::as_ptr(image) as usize) {
                let [w, h] = image.size;
                let bytes = (w as usize)
                    .checked_mul(h as usize)
                    .and_then(|n| n.checked_mul(4))
                    .ok_or("twilight-asset-invalid")?;
                if w == 0 || h == 0 || bytes != image.rgba.len() {
                    return Err("twilight-asset-invalid");
                }
                if w > 512 || h > 512 {
                    return Err("twilight-asset-too-complex");
                }
                texture_bytes = texture_bytes.saturating_add(bytes);
            }
        }
        if texture_bytes > 64 * 1024 * 1024 {
            return Err("twilight-asset-too-complex");
        }
        if part.indices.is_empty() {
            continue;
        }
        for v in part.vertices.iter() {
            let p = Vec3::from_array(v.position);
            if !p.is_finite()
                || v.normal
                    .iter()
                    .chain(&v.uv)
                    .chain(&v.weights)
                    .any(|x| !x.is_finite())
                || v.weights.iter().any(|w| *w < 0.0)
            {
                return Err("twilight-asset-invalid");
            }
            let p = if let Some(skin) = &part.skin {
                let mut out = Vec3::ZERO;
                for i in 0..4 {
                    if v.weights[i] > 0.0 {
                        let m = skin
                            .rest
                            .get(v.joints[i] as usize)
                            .ok_or("twilight-asset-invalid")?;
                        out += m.transform_point3(p) * v.weights[i];
                    }
                }
                out
            } else {
                p
            };
            if !p.is_finite() {
                return Err("twilight-asset-invalid");
            }
            // Preview-only bound, independent of the world's rendering and LOD.
            // It keeps camera/uniform arithmetic far inside finite GPU ranges.
            if p.abs().max_element() > 1_000_000.0 {
                return Err("twilight-asset-too-complex");
            }
            min = min.min(p);
            max = max.max(p);
        }
    }
    if !min.is_finite() || !max.is_finite() {
        return Err("twilight-asset-empty");
    }
    let center = min * 0.5 + max * 0.5;
    let radius = ((max * 0.5 - min * 0.5).length()).max(0.01);
    if !center.is_finite() || !radius.is_finite() {
        return Err("twilight-asset-invalid");
    }
    Ok(Arc::new(Model {
        parts,
        center,
        radius,
    }))
}

fn mesh_model(view: crate::scene::meshes::MeshView) -> Result<Arc<Model>, &'static str> {
    let bytes = view.lod_section(3).ok_or("twilight-asset-empty")?;
    let faces = aurora_assets::decode_mesh_lod(bytes).map_err(|_| "twilight-asset-invalid")?;
    let n = faces.iter().map(|f| f.positions.len()).sum::<usize>();
    let i = faces.iter().map(|f| f.indices.len()).sum::<usize>();
    if n > MAX_VERTICES || i > MAX_INDICES {
        return Err("twilight-asset-too-complex");
    }
    let mut parts = Vec::new();
    for f in faces.into_iter().filter(|f| !f.is_empty()) {
        let vertices = f
            .positions
            .iter()
            .enumerate()
            .map(|(i, p)| {
                Vertex::new(
                    *p,
                    f.normals.get(i).copied().unwrap_or([0.0, 0.0, 1.0]),
                    f.uvs.get(i).copied().unwrap_or_default(),
                )
            })
            .collect::<Vec<_>>()
            .into();
        parts.push(Part {
            diagnostic: false,
            vertices,
            indices: f
                .indices
                .into_iter()
                .map(u32::from)
                .collect::<Vec<_>>()
                .into(),
            textures: Default::default(),
            material: Material::default(),
            skin: None,
        });
    }
    fit_parts(parts)
}

type Reply = (u64, Uuid, Uuid, Result<Arc<Model>, &'static str>);
pub(crate) struct AssetPreview {
    tx: mpsc::Sender<Reply>,
    rx: mpsc::Receiver<Reply>,
    key: Option<(Uuid, Uuid, i32)>,
    epoch: u64,
    pending: bool,
    mesh: Option<Uuid>,
    checked: Instant,
}
impl Default for AssetPreview {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            tx,
            rx,
            key: None,
            epoch: 0,
            pending: false,
            mesh: None,
            checked: Instant::now() - Duration::from_secs(2),
        }
    }
}
impl AssetPreview {
    pub(crate) fn update(
        &mut self,
        world: &World,
        scene: &mut Scene,
        ctx: &egui::Context,
        selection: Option<Uuid>,
        active: bool,
    ) {
        ctx.data_mut(|d| {
            d.insert_temp(
                egui::Id::unique("twilight-asset-studio-blocked"),
                world.rlva_studio_refused(),
            )
        });
        let it = active
            .then(|| selected(&world.inventory, selection))
            .flatten();
        let it = it.filter(|it| allowed(&world.inventory, it) && !world.rlva_studio_refused());
        let key = it.map(|it| (it.id, it.asset_id, it.asset_type));
        if key != self.key {
            if let Some(old) = self.mesh.take() {
                scene.meshes.unwant(&old);
            }
            self.key = key;
            self.epoch = self.epoch.wrapping_add(1);
            self.checked = Instant::now() - Duration::from_secs(2);
            ctx.data_mut(|d| d.remove::<Ready>(egui::Id::unique(READY)));
            if let Some((id, asset, 49)) = key {
                if !asset.is_nil()
                    && !crate::asset_safety::blocked(
                        crate::asset_safety::Kind::Mesh,
                        asset.as_u128(),
                    )
                {
                    scene.meshes.want(asset, 3);
                    self.mesh = Some(asset);
                }
                publish(
                    ctx,
                    Ready {
                        item: id,
                        asset,
                        model: None,
                        message: "twilight-asset-loading",
                    },
                );
            }
        }
        while let Ok((epoch, item, asset, result)) = self.rx.try_recv() {
            self.pending = false;
            if epoch == self.epoch && self.key.is_some_and(|k| k.0 == item && k.1 == asset) {
                let (model, message) = match result {
                    Ok(model) => (Some(model), ""),
                    Err(key) => (None, key),
                };
                publish(
                    ctx,
                    Ready {
                        item,
                        asset,
                        model,
                        message,
                    },
                );
            }
        }
        let Some(it) = it else {
            return;
        };
        if self.pending || self.checked.elapsed() < Duration::from_millis(650) {
            return;
        }
        let tx = self.tx.clone();
        let wake = ctx.clone();
        let epoch = self.epoch;
        let item = it.id;
        let asset = it.asset_id;
        match it.asset_type {
            49 => {
                self.checked = Instant::now();
                if asset.is_nil()
                    || crate::asset_safety::blocked(
                        crate::asset_safety::Kind::Mesh,
                        asset.as_u128(),
                    )
                {
                    if let Some(old) = self.mesh.take() {
                        scene.meshes.unwant(&old);
                    }
                    publish(
                        ctx,
                        Ready {
                            item,
                            asset,
                            model: None,
                            message: "twilight-asset-unavailable",
                        },
                    );
                    return;
                }
                if self.mesh.is_none() {
                    scene.meshes.want(asset, 3);
                    self.mesh = Some(asset);
                }
                if ready(ctx, item, asset).is_some_and(|r| {
                    r.model.is_some()
                        || matches!(
                            r.message,
                            "twilight-asset-invalid"
                                | "twilight-asset-too-complex"
                                | "twilight-asset-empty"
                        )
                }) {
                    return;
                }
                if scene.meshes.failed(&asset) {
                    publish(
                        ctx,
                        Ready {
                            item,
                            asset,
                            model: None,
                            message: "twilight-asset-unavailable",
                        },
                    );
                    return;
                }
                let Some(view) = scene
                    .meshes
                    .view(&asset)
                    .filter(|v| v.lod_section(3).is_some())
                else {
                    return;
                };
                self.pending = true;
                self.checked = Instant::now();
                scene.jobs.run(move || {
                    let result = mesh_model(view);
                    if matches!(result, Err("twilight-asset-invalid")) {
                        crate::asset_safety::flag(
                            crate::asset_safety::Kind::Mesh,
                            asset.as_u128(),
                            "Inventory preview mesh contained invalid geometry",
                        );
                    }
                    let _ = tx.send((epoch, item, asset, result));
                    wake.request_repaint();
                });
            }
            6 => {
                self.checked = Instant::now();
                let Some(root) = world.worn_attachment(&item) else {
                    publish(
                        ctx,
                        Ready {
                            item,
                            asset,
                            model: None,
                            message: "twilight-asset-object-unloaded",
                        },
                    );
                    return;
                };
                let Some(input) = crate::shape_editor::preview::InventoryPreviewInput::capture(
                    world, scene, root,
                ) else {
                    publish(
                        ctx,
                        Ready {
                            item,
                            asset,
                            model: None,
                            message: "twilight-asset-unavailable",
                        },
                    );
                    return;
                };
                let key = input.key;
                let old = ctx.data(|d| {
                    d.get_temp::<(Uuid, u64)>(egui::Id::unique("twilight-asset-object-key"))
                });
                if old == Some((item, key)) && ready(ctx, item, asset).is_some() {
                    return;
                }
                ctx.data_mut(|d| {
                    d.insert_temp(egui::Id::unique("twilight-asset-object-key"), (item, key))
                });
                let lib = world.avatar_lib.clone();
                let values = world.server_visual_params().to_vec();
                self.pending = true;
                scene.jobs.run(move || {
                    let result = input.prepare(&lib, &values);
                    let _ = tx.send((epoch, item, asset, result));
                    wake.request_repaint();
                });
            }
            _ => {}
        }
    }
}
