//! Actual alpha ordering and parent-list insertion code, without a grid/GPU.
#![allow(dead_code)]
mod world {
    use std::collections::HashMap;
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
    pub struct ObjKey {
        pub region: u64,
        pub local_id: u32,
    }
    #[derive(Clone, Default)]
    pub struct Object {
        pub key: ObjKey,
        pub parent_id: u32,
        pub parent_region: u64,
        pub parent_order: u64,
        pub state: u8,
        pub avatar: bool,
        pub pcode: u8,
        pub full_id: u128,
    }
    pub struct ObjectUpdate { pub full_id: u128, pub pcode: u8, pub state: u8 }
    impl Object {
        pub fn is_avatar(&self) -> bool {
            self.avatar
        }
        pub fn attachment_point(&self) -> u8 {
            self.state.rotate_left(4)
        }
        pub fn parent_key(&self) -> Option<ObjKey> {
            (self.parent_id != 0).then_some(ObjKey {
                region: self.parent_region,
                local_id: self.parent_id,
            })
        }
    }
    #[derive(Default)]
    pub struct ObjectStore {
        pub slots: Vec<Option<Object>>,
        children: HashMap<ObjKey, Vec<usize>>,
        parent_serial: u64,
    }
    impl ObjectStore {
        pub fn get(&self, idx: usize) -> Option<&Object> {
            self.slots.get(idx)?.as_ref()
        }
        pub fn get_mut(&mut self, idx: usize) -> Option<&mut Object> {
            self.slots.get_mut(idx)?.as_mut()
        }
        pub fn parent_of(&self, o: &Object) -> Option<usize> {
            let key = o.parent_key()?;
            self.slots
                .iter()
                .position(|s| s.as_ref().is_some_and(|o| o.key == key))
        }
        pub fn add(&mut self, object: Object) -> usize {
            let idx = self.slots.len();
            self.slots.push(Some(object));
            self.link(idx);
            idx
        }
        pub fn replace(&mut self, idx: usize, object: Object) {
            self.unlink(idx);
            self.slots[idx] = Some(object);
            self.link(idx);
        }
        pub fn remove(&mut self, idx: usize) {
            self.unlink(idx);
            self.slots[idx] = None;
        }
        pub fn link_again(&mut self, idx: usize) {
            self.link(idx);
        }
    }
    include!(env!("TWILIGHT_PARENT_ORDER"));
    pub fn check_attachment_state_boundaries() {
        let mut object = Object { full_id: 42, pcode: 47, state: 0, ..Default::default() };
        let mut update = ObjectUpdate { full_id: 42, pcode: 47, state: 1 };
        assert!(!object.attachment_list_changed(&update), "seated/avatar state does not reorder a parent's list");
        object.pcode = 255; update.pcode = 255;
        assert!(!object.attachment_list_changed(&update), "tree state is not an attachment point");
        object.pcode = aurora_prim::params::LL_PCODE_VOLUME; update.pcode = object.pcode;
        assert!(object.attachment_list_changed(&update), "first attachment to an existing avatar parent");
        object.state = 1; update.state = 2;
        assert!(object.attachment_list_changed(&update), "changing point appends at the new point");
        update.state = 1;
        assert!(!object.attachment_list_changed(&update), "normal full updates keep order");
        update.full_id = 43;
        assert!(object.attachment_list_changed(&update), "reused simulator ID is a new insertion");
    }
    #[derive(Default)]
    pub struct World {
        pub objects: ObjectStore,
    }
}
#[path = "../upstream/crates/aurora-viewer/src/scene/blend_order.rs"]
mod actual_order;

#[test]
fn attachment_order_survives_id_changes_slot_reuse_and_camera_motion() {
    use actual_order::{BlendEntry, RigOrder, sort};
    use aurora_render::{DrawCmd, RiggedBlendDepth};
    use world::{ObjKey, Object, World};
    world::check_attachment_state_boundaries();
    let mut world = World::default();
    let avatar = world.objects.add(Object {
        key: ObjKey {
            region: 1,
            local_id: 10,
        },
        avatar: true,
        ..Default::default()
    });
    let object = |id, point| Object {
        key: ObjKey {
            region: 1,
            local_id: id,
        },
        parent_region: 1,
        parent_id: 10,
        state: u8::rotate_left(point, 4),
        ..Default::default()
    };
    let first = world.objects.add(object(9000, 2));
    let second = world.objects.add(object(7, 2));
    let a = RigOrder::of(&world, first, avatar, false);
    let b = RigOrder::of(&world, second, avatar, true);
    assert!(b.root > a.root, "arrival order, not simulator local ID");
    world.objects.link_again(second);
    assert_eq!(
        RigOrder::of(&world, second, avatar, true).root,
        b.root,
        "normal updates retain insertion order"
    );
    world.objects.remove(first);
    world.objects.replace(first, object(3, 2));
    let newer = RigOrder::of(&world, first, avatar, false);
    assert!(
        newer.root > b.root,
        "slot reuse cannot move a new attachment behind an old one"
    );
    world.objects.get_mut(second).unwrap().key.local_id = 60000;
    assert_eq!(
        RigOrder::of(&world, second, avatar, true).root,
        b.root,
        "renumbering does not reorder attachments"
    );
    let make = |record, rig, distance| BlendEntry {
        cmd: DrawCmd {
            record,
            index_count: 3,
            first_index: 0,
            base_vertex: 0,
            bounds: [0.0; 4],
        },
        rig,
        rigged: rig.is_some(),
        object: record,
        face: 0,
        distance,
        glow: false,
        double_sided: false,
    };
    for distances in [[1.0, 100.0], [100.0, 1.0], [0.0, 0.0]] {
        let mut entries = [
            make(1, Some(b), distances[0]),
            make(2, Some(newer), distances[1]),
            make(3, None, 500.0),
        ];
        assert_eq!(sort(&mut entries, true), 2);
        assert_eq!(
            entries.map(|e| e.cmd.record),
            [2, 1, 3],
            "facial flag and view distance do not override insertion order"
        );
    }
    assert!(actual_order::rigged_apart());
    assert_eq!(
        actual_order::depth_mode(),
        RiggedBlendDepth::Write,
        "the normal default is the native rigged depth-writing pass"
    );
}
