//! Exercise the actual App bridge with controlled world/menu/build boundaries.
#![allow(dead_code)]
use std::{cell::RefCell, time::Instant};
type Uuid = u128;
#[derive(Clone, Copy, Debug, PartialEq)]
struct Vec3;
struct Context(RefCell<Option<(Uuid, (f32, f32))>>);
#[derive(Default)]
struct Rlva {
    hidden: bool,
}
impl Rlva {
    fn has(&self, _: &str) -> bool {
        self.hidden
    }
}
#[derive(Clone, Copy)]
struct Object {
    key: u64,
}
struct Objects(Option<Object>);
impl Objects {
    fn get(&self, i: usize) -> Option<&Object> {
        if i == 0 { self.0.as_ref() } else { None }
    }
}
struct Agent {
    position: Vec3,
}
struct World {
    rlva: Rlva,
    objects: Objects,
    agent: Agent,
    own_item: Option<Uuid>,
    allowed: bool,
}
impl World {
    fn worn_attachment(&self, item: &Uuid) -> Option<usize> {
        (self.own_item == Some(*item)).then_some(0)
    }
    fn rlva_can_designate(&self, _: usize, _: Option<Vec3>) -> bool {
        self.allowed
    }
}
struct Scene;
impl Scene {
    fn object_transform(_: &World, _: usize, _: Instant, _: usize) -> Option<(Vec3, (), bool)> {
        Some((Vec3, (), false))
    }
}
mod ui {
    pub mod twilight_equipment {
        pub(crate) fn take_menu_request(ctx: &super::super::Context) -> Option<(u128, (f32, f32))> {
            ctx.0.borrow_mut().take()
        }
    }
    pub mod context {
        #[derive(Debug, PartialEq)]
        pub enum Target {
            Attachment { key: u64 },
        }
        pub struct ContextMenu {
            pub pos: (f32, f32),
            pub point: super::super::Vec3,
            pub target: Target,
            pub pie_path: Vec<usize>,
            pub pie_input_frame: Option<u64>,
        }
    }
}
#[derive(Default)]
struct Build {
    open: bool,
    releases: usize,
    selects: usize,
    closes: usize,
}
impl Build {
    fn release_menu_selection(&mut self, _: &World) {
        self.releases += 1;
    }
    fn close(&mut self, _: &mut World, _: &mut ()) {
        self.open = false;
        self.closes += 1;
    }
    fn select_for_menu_near(&mut self, _: &mut World, _: &(), _: usize, extend: bool, near: bool) {
        assert!(!extend && !near);
        self.selects += 1;
    }
}
mod build {
    pub struct BuildTool;
    impl BuildTool {
        pub fn menu_only(_: &super::World, _: usize) -> bool {
            true
        }
    }
    pub fn menu_selectable(_: &super::World, _: usize, _: bool) -> bool {
        true
    }
}
struct Settings {
    build: (),
}
#[derive(Default)]
struct Input {
    pointer_menu: bool,
}
struct App {
    egui_ctx: Context,
    world: World,
    build: Build,
    settings: Settings,
    twilight_input: Input,
    context_menu: Option<ui::context::ContextMenu>,
    online: bool,
    particle_only: bool,
    reset: usize,
    flushes: usize,
}
impl App {
    fn in_world(&self) -> bool {
        self.online
    }
    fn object_menu_pick(
        &mut self,
        picked: Option<usize>,
        ray: Option<()>,
        particles: Vec<()>,
        only: bool,
    ) {
        assert_eq!(picked, Some(0));
        assert!(ray.is_none() && particles.is_empty());
        self.particle_only = only;
        self.reset += 1;
    }
    fn flush_build(&mut self) {
        self.flushes += 1;
    }
}
#[path = "../overlay/attachment_menu.rs"]
mod actual_bridge;
fn fixture() -> App {
    App {
        egui_ctx: Context(RefCell::new(Some((42, (30.0, 40.0))))),
        world: World {
            rlva: Rlva::default(),
            objects: Objects(Some(Object { key: 99 })),
            agent: Agent { position: Vec3 },
            own_item: Some(42),
            allowed: true,
        },
        build: Build {
            open: true,
            ..Default::default()
        },
        settings: Settings { build: () },
        twilight_input: Input::default(),
        context_menu: None,
        online: true,
        particle_only: true,
        reset: 0,
        flushes: 0,
    }
}
#[test]
fn list_click_opens_normal_attachment_target_and_clears_old_particle_pick() {
    let mut a = fixture();
    a.twilight_attachment_menu();
    let menu = a.context_menu.as_ref().unwrap();
    assert_eq!(menu.target, ui::context::Target::Attachment { key: 99 });
    assert_eq!(menu.pos, (30.0, 40.0));
    assert!(!a.particle_only);
    assert_eq!(a.reset, 1);
    assert_eq!(a.build.selects, 1);
    assert_eq!(a.build.releases, 1);
    assert_eq!(a.build.closes, 1);
    assert!(a.twilight_input.pointer_menu);
    a.twilight_attachment_menu();
    assert_eq!(a.reset, 1, "request consumed once");
}
#[test]
fn removed_or_foreign_attachment_cannot_use_a_stale_list_request() {
    for missing_object in [false, true] {
        let mut a = fixture();
        if missing_object {
            a.world.objects.0 = None;
        } else {
            a.world.own_item = Some(100);
        }
        a.twilight_attachment_menu();
        assert!(a.context_menu.is_none());
        assert_eq!(a.build.selects, 0);
        assert_eq!(a.reset, 0);
    }
}
#[test]
fn restrictions_and_logout_refuse_the_menu_before_changing_selection() {
    for gate in 0..3 {
        let mut a = fixture();
        match gate {
            0 => a.world.rlva.hidden = true,
            1 => a.world.allowed = false,
            _ => a.online = false,
        };
        a.twilight_attachment_menu();
        assert!(a.context_menu.is_none());
        assert_eq!(a.build.releases, 0);
        assert_eq!(a.build.selects, 0);
        assert!(!a.twilight_input.pointer_menu);
    }
}
