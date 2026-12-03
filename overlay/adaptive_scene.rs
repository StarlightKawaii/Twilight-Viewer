//! Sample metadata in bounded slices; no downloads, readback or filesystem IO.
use super::*;
use crate::adaptive_detail::{self, Kind, Load, Plan};
#[derive(Default)]
pub(super) struct AdaptiveState {
    at: Option<Instant>,
    queue: Vec<(usize, Uuid)>,
    avatar_textures: HashMap<Uuid, HashSet<Uuid>>,
    avatar_mesh: HashMap<Uuid, u64>,
    scenery_textures: HashSet<Uuid>,
    scenery_mesh: Vec<Load>,
    protected: HashSet<Uuid>,
    last_steps: Option<u16>,
    last_exempt: HashSet<Uuid>,
    pub loads: Vec<Load>,
    pub plan: Plan,
}
impl Scene {
    pub(crate) fn twilight_adaptive_plan(
        &mut self,
        world: &World,
        exempt: &HashSet<Uuid>,
        steps: u16,
        on: bool,
    ) -> HashSet<u128> {
        let mut refreshed = false;
        if !on && self.twilight_detail.last_steps.is_none() {
            return HashSet::new();
        }
        if on {
            if self.twilight_detail.queue.is_empty()
                && self
                    .twilight_detail
                    .at
                    .is_none_or(|at| at.elapsed().as_secs_f32() >= 2.0)
            {
                let d = &mut self.twilight_detail;
                d.at = Some(Instant::now());
                d.avatar_textures.clear();
                d.avatar_mesh.clear();
                d.scenery_textures.clear();
                d.scenery_mesh.clear();
                d.protected.clear();
                d.queue = world.objects.iter().map(|(i, o)| (i, o.full_id)).collect();
            }
            let sampling = !self.twilight_detail.queue.is_empty();
            let mut finish = false;
            for _ in 0..128 {
                let Some((i, id)) = self.twilight_detail.queue.pop() else {
                    break;
                };
                let Some(o) = world
                    .objects
                    .get(i)
                    .filter(|o| o.full_id == id && !o.is_client_preview())
                else {
                    continue;
                };
                let Some(g) = self.gpu.get(i) else { continue };
                if g.hidden || g.parcel_hidden || g.rlva_hidden {
                    continue;
                }
                let hud = g.hud || world.hud_root(i).is_some();
                let Some((pos, _, _)) = Self::object_transform(world, i, Instant::now(), 0) else {
                    continue;
                };
                if !hud && pos.distance_squared(world.agent.position) > self.draw_distance.powi(2) {
                    continue;
                }
                let owner = if o.is_avatar() {
                    Some(id)
                } else {
                    Self::wearer_avatar(world, i).map(|a| a.0)
                };
                let textures: HashSet<_> = g
                    .faces
                    .iter()
                    .flat_map(|f| std::iter::once(f.tex_id).chain(f.aux_tex))
                    .filter(|id| !id.is_nil())
                    .collect();
                let triangles = o
                    .visual_volume()
                    .sculpt
                    .filter(|_| o.visual_volume().is_mesh())
                    .and_then(|s| self.meshes.meta(&s.texture))
                    .map_or(0, |m| u64::from(m.lod_bytes[3].saturating_sub(384)) / 16);
                let d = &mut self.twilight_detail;
                if hud || owner.is_some_and(|a| a == world.agent_id || exempt.contains(&a)) {
                    d.protected.extend(textures);
                } else if let Some(av) = owner {
                    // Any avatar use protects a shared texture from a scenery cap.
                    d.protected.extend(textures.iter().copied());
                    d.avatar_textures.entry(av).or_default().extend(textures);
                    *d.avatar_mesh.entry(av).or_default() += triangles;
                } else {
                    d.scenery_textures.extend(textures);
                    if triangles >= 50_000 {
                        d.scenery_mesh.push(Load {
                            id: id.as_u128(),
                            kind: Kind::Mesh,
                            bytes: 0,
                            triangles,
                        });
                    }
                }
                if self.twilight_detail.queue.is_empty() {
                    finish = true;
                }
            }
            // An empty or entirely skipped final slice also completes.
            if sampling && self.twilight_detail.queue.is_empty() {
                finish = true;
            }
            if finish {
                let bytes = |id: &Uuid| {
                    self.textures
                        .known_size(id)
                        .map_or(0, |(w, h)| u64::from(w) * u64::from(h) * 16 / 3)
                };
                let d = &self.twilight_detail;
                let mut loads = d.scenery_mesh.clone();
                loads.extend(
                    d.scenery_textures
                        .iter()
                        .filter(|id| !d.protected.contains(id))
                        .filter_map(|id| {
                            let size = bytes(id);
                            (size >= 4 * 1024 * 1024).then_some(Load {
                                id: id.as_u128(),
                                kind: Kind::Texture,
                                bytes: size,
                                triangles: 0,
                            })
                        }),
                );
                for (id, textures) in &d.avatar_textures {
                    let size = textures.iter().map(bytes).sum();
                    let triangles = d.avatar_mesh.get(id).copied().unwrap_or(0);
                    if size > 0 || triangles > 0 {
                        loads.push(Load {
                            id: id.as_u128(),
                            kind: Kind::Avatar,
                            bytes: size,
                            triangles,
                        });
                    }
                }
                // A mist body no longer holds its old GPU textures/meshes.
                // Keep its last full cost until it is restored or leaves.
                for old in &d.loads {
                    if old.kind == Kind::Avatar
                        && world
                            .objects
                            .index_of_uuid(&Uuid::from_u128(old.id))
                            .is_some_and(|i| self.twilight_club_mist.contains(&i))
                    {
                        loads.retain(|l| l.kind != Kind::Avatar || l.id != old.id);
                        loads.push(*old);
                    }
                }
                self.twilight_detail.loads = loads;
                refreshed = true;
            }
        }
        if on
            && !refreshed
            && self.twilight_detail.last_steps == Some(steps)
            && &self.twilight_detail.last_exempt == exempt
        {
            return self.twilight_detail.plan.avatars.clone();
        }
        self.twilight_detail.last_steps = on.then_some(steps);
        self.twilight_detail.last_exempt.clone_from(exempt);
        let loads: Vec<_> = self
            .twilight_detail
            .loads
            .iter()
            .copied()
            .filter(|l| {
                l.kind != Kind::Avatar
                    || (!exempt.contains(&Uuid::from_u128(l.id))
                        && world
                            .objects
                            .index_of_uuid(&Uuid::from_u128(l.id))
                            .is_some())
            })
            .collect();
        let plan = if on {
            adaptive_detail::plan(&loads, steps)
        } else {
            Plan::default()
        };
        if plan.meshes != self.twilight_detail.plan.meshes {
            for id in plan
                .meshes
                .keys()
                .chain(self.twilight_detail.plan.meshes.keys())
            {
                if let Some(i) = world.objects.index_of_uuid(&Uuid::from_u128(*id)) {
                    self.sets.dirty.insert(i);
                }
            }
        }
        self.textures.twilight_limits = plan
            .textures
            .iter()
            .map(|id| (Uuid::from_u128(*id), 512))
            .collect();
        let avatars = plan.avatars.clone();
        self.twilight_detail.plan = plan;
        avatars
    }
}
