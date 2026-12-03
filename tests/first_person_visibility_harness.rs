//! Production CPU visibility and renderer bin selection, without a GPU or grid.
#![allow(dead_code)]
use aurora_render::gpu_cull::*;
use glam::{Mat4, Vec3};
use std::collections::HashMap;
struct Object {
    parent: Option<usize>,
    point: u8,
    avatar: bool,
}
impl Object {
    fn is_avatar(&self) -> bool {
        self.avatar
    }
    fn attachment_point(&self) -> u8 {
        self.point
    }
}
struct Objects(Vec<Object>);
impl Objects {
    fn get(&self, i: usize) -> Option<&Object> {
        self.0.get(i)
    }
    fn parent_of(&self, o: &Object) -> Option<usize> {
        o.parent
    }
}
struct Point {
    hud: bool,
    visible_in_first_person: bool,
}
struct Library {
    attach_points: HashMap<u8, Point>,
}
struct World {
    objects: Objects,
    avatar_lib: Library,
}
struct ObjGpu {
    hud: bool,
    first_person_hidden: bool,
    wearer: Option<usize>,
}
impl ObjGpu {
    fn avatar(&self, _: usize) -> Option<usize> {
        self.wearer
    }
}
struct Scene {
    first_person: Option<bool>,
    agent_idx: Option<usize>,
}
include!(env!("TWILIGHT_HEAD_VISIBILITY"));
#[test]
fn linked_head_parts_hide_only_for_the_local_first_person_view_and_huds_stay_visible() {
    let w = World {
        objects: Objects(vec![
            Object {
                parent: None,
                point: 0,
                avatar: true,
            },
            Object {
                parent: Some(0),
                point: 2,
                avatar: false,
            },
            Object {
                parent: Some(1),
                point: 0,
                avatar: false,
            },
        ]),
        avatar_lib: Library {
            attach_points: HashMap::from([(
                2,
                Point {
                    hud: false,
                    visible_in_first_person: false,
                },
            )]),
        },
    };
    assert!(Scene::attachment_first_person_hidden(&w, 1));
    assert!(
        Scene::attachment_first_person_hidden(&w, 2),
        "linked head parts inherit their attachment root"
    );
    for mode in [None, Some(true), Some(false), None] {
        let scene = Scene {
            first_person: mode,
            agent_idx: Some(0),
        };
        assert_eq!(
            scene.first_person_object_visible(
                1,
                &ObjGpu {
                    hud: false,
                    first_person_hidden: true,
                    wearer: Some(0)
                }
            ),
            mode.is_none()
        );
        assert_eq!(
            scene.first_person_object_visible(
                1,
                &ObjGpu {
                    hud: false,
                    first_person_hidden: false,
                    wearer: Some(0)
                }
            ),
            mode != Some(false)
        );
        assert!(scene.first_person_object_visible(
            1,
            &ObjGpu {
                hud: false,
                first_person_hidden: true,
                wearer: Some(99)
            }
        ));
        assert!(scene.first_person_object_visible(
            1,
            &ObjGpu {
                hud: true,
                first_person_hidden: true,
                wearer: Some(0)
            }
        ));
    }
}
#[test]
fn renderer_keeps_body_other_people_shadows_reflections_and_third_person_complete() {
    let planes = [[0.0; 4]; 6];
    let cascade = Mat4::IDENTITY.to_cols_array_2d();
    let mut frame = CullFrame {
        planes,
        water: planes,
        water_air: planes,
        mirror: planes,
        probe: planes,
        probe_eye: [0.0; 4],
        spots: [planes; 16],
        cascades: [cascade; 3],
        probe_shadow: cascade,
        shadow_planes: [[[0.0; 4]; 12]; 3],
        eye: [0.0, 0.0, 0.0, 64.0],
        dist: [64.0, 32.0, 2000.0, 0.0],
        sizes: [
            0,
            3,
            0,
            frame_flags::SHADOWS
                | frame_flags::REFLECTIONS
                | frame_flags::WATER
                | frame_flags::MIRROR,
        ],
        groups: [0; 4],
    };
    let mut objects = vec![
        CullObject {
            flags: object_flags::ACTIVE | object_flags::AVATAR,
            avatar: 0,
            state: avatar_state::FULL,
            ..CullObject::NONE
        };
        3
    ];
    objects[1].flags =
        object_flags::ACTIVE | object_flags::RIGGED | object_flags::FIRST_PERSON_HIDDEN;
    objects[2].avatar = 2;
    let spheres = vec![(Vec3::ZERO, 1.0); 3];
    let faces = [
        CullFace {
            object: 0,
            bits: pass::OPAQUE | FACE_FIRST,
            ..CullFace::NONE
        },
        CullFace {
            object: 0,
            bits: pass::OPAQUE | FACE_FIRST_PERSON_HIDDEN,
            ..CullFace::NONE
        },
        CullFace {
            object: 1,
            bits: pass::OPAQUE | FACE_FIRST,
            ..CullFace::NONE
        },
        CullFace {
            object: 2,
            bits: pass::OPAQUE | FACE_FIRST_PERSON_HIDDEN,
            ..CullFace::NONE
        },
    ];
    let original: Vec<_> = (0..4)
        .map(|i| face_bins(&frame, &faces, &objects, &spheres, i))
        .collect();
    assert!(original.iter().all(|v| v.0 & 1 != 0));
    frame.groups[1] = 1;
    frame.sizes[3] |= frame_flags::FIRST_PERSON | frame_flags::SHOW_SELF;
    for i in 0..4 {
        let now = face_bins(&frame, &faces, &objects, &spheres, i);
        if i == 1 || i == 2 {
            assert_eq!(now.0 & 15, 0);
            assert_eq!(now.0 & !15, original[i].0 & !15);
        } else {
            assert_eq!(now, original[i]);
        }
    }
    frame.sizes[3] &= !frame_flags::FIRST_PERSON;
    for i in 0..4 {
        assert_eq!(
            face_bins(&frame, &faces, &objects, &spheres, i),
            original[i]
        );
    }
}
