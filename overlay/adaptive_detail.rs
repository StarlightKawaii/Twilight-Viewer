//! Cost-ranked, local quality relief. Estimates are not proof of an attack.
use std::collections::{HashMap, HashSet};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Avatar,
    Texture,
    Mesh,
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Load {
    pub id: u128,
    pub kind: Kind,
    pub bytes: u64,
    pub triangles: u64,
}
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub(crate) struct Plan {
    pub avatars: HashSet<u128>,
    pub textures: HashSet<u128>,
    pub meshes: HashMap<u128, u8>,
}
/// Compare the remaining total cost of scenery with avatars, then take the
/// heaviest member of the heavier group. IDs settle ties without flicker.
pub(crate) fn plan(loads: &[Load], steps: u16) -> Plan {
    let mut p = Plan::default();
    for step in 0..steps {
        // Texture relief gets fifteen seconds first. Mesh quality is a
        // separate, later stage, never a global LOD reduction.
        let mesh = step >= 5 && step % 2 == 1;
        let eligible = |l: &&Load| match l.kind {
            Kind::Avatar => !p.avatars.contains(&l.id),
            Kind::Texture => !mesh && !p.textures.contains(&l.id),
            Kind::Mesh => mesh && !p.meshes.contains_key(&l.id),
        };
        let cost = |l: &Load| if mesh { l.triangles } else { l.bytes };
        let candidates: Vec<_> = loads
            .iter()
            .filter(eligible)
            .filter(|l| cost(l) > 0)
            .collect();
        let (mut avatars, mut scenery) = (0u64, 0u64);
        for l in &candidates {
            if l.kind == Kind::Avatar {
                avatars = avatars.saturating_add(cost(l));
            } else {
                scenery = scenery.saturating_add(cost(l));
            }
        }
        let choose_avatar = avatars > scenery;
        let chosen = candidates
            .into_iter()
            .filter(|l| (l.kind == Kind::Avatar) == choose_avatar)
            .max_by(|a, b| cost(a).cmp(&cost(b)).then_with(|| b.id.cmp(&a.id)));
        let Some(l) = chosen else { continue };
        match l.kind {
            Kind::Avatar => {
                p.avatars.insert(l.id);
            }
            Kind::Texture => {
                p.textures.insert(l.id);
            }
            Kind::Mesh => {
                p.meshes.insert(l.id, 2);
            }
        }
    }
    p
}
#[cfg(test)]
mod tests {
    use super::*;
    fn load(id: u128, kind: Kind, bytes: u64, triangles: u64) -> Load {
        Load {
            id,
            kind,
            bytes,
            triangles,
        }
    }
    #[test]
    fn texture_heavy_avatars_are_taken_first_and_only_as_needed() {
        let l = [
            load(1, Kind::Avatar, 10, 30),
            load(2, Kind::Avatar, 100, 10),
            load(3, Kind::Avatar, 40, 20),
        ];
        assert_eq!(plan(&l, 1).avatars, HashSet::from([2]));
        assert_eq!(plan(&l, 2).avatars, HashSet::from([2, 3]));
        assert!(plan(&l, 0).avatars.is_empty());
    }
    #[test]
    fn a_heavier_scene_takes_priority_over_avatars() {
        let l = [
            load(1, Kind::Avatar, 80, 10),
            load(2, Kind::Texture, 100, 0),
            load(3, Kind::Texture, 70, 0),
        ];
        let p = plan(&l, 1);
        assert_eq!(p.textures, HashSet::from([2]));
        assert!(p.avatars.is_empty());
    }
    #[test]
    fn mesh_relief_is_late_selective_and_heaviest_group_first() {
        let mut l = vec![
            load(1, Kind::Avatar, 0, 80),
            load(2, Kind::Mesh, 0, 100),
            load(3, Kind::Mesh, 0, 70),
        ];
        assert!(plan(&l, 5).meshes.is_empty());
        assert_eq!(plan(&l, 6).meshes, HashMap::from([(2, 2)]));
        l[0].triangles = 200;
        assert_eq!(plan(&l, 6).avatars, HashSet::from([1]));
    }
    #[test]
    fn shared_scene_texture_ids_are_counted_once_by_snapshot_contract() {
        let l = [
            load(7, Kind::Texture, 100, 0),
            load(1, Kind::Avatar, 50, 10),
        ];
        let p = plan(&l, 4);
        assert_eq!(p.textures.len(), 1);
        assert_eq!(p.avatars.len(), 1);
    }
}
