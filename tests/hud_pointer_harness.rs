//! Runs the actual HUD routing module with inert scene/media/network doubles.
//! No window, cursor capture, saved settings, account, or grid is accessed.
#![allow(dead_code)]
use std::ops::Sub;
#[derive(Clone, Copy, Default)] struct Vec3(f32);
impl Sub for Vec3 { type Output = Self; fn sub(self, rhs: Self) -> Self { Self(self.0-rhs.0) } }
impl Vec3 { fn dot(self, rhs: Self) -> f32 { self.0*rhs.0 } }
type Ray = (Vec3, Vec3);
mod aurora_media {
    #[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Modifiers { pub control: bool, pub alt: bool, pub shift: bool, pub command: bool }
}
mod script_clicks {
    #[derive(Clone, Copy, PartialEq, Eq)] pub enum Gun { Script, Grab }
    impl Gun {
        pub fn of(taken: bool) -> Self { if taken { Self::Script } else { Self::Grab } }
        pub fn bits(self) -> (u32,u32) { if self==Self::Script {(1,2)} else {(4,8)} }
    }
}
mod click_pick { pub enum Click { Gun { at_cursor: bool } } }
mod build {
    pub mod hud_drag {
        pub struct HudDrag;
        impl HudDrag { pub fn start(w: &crate::World, _: usize, _: (), _: (f32,f32)) -> Option<Self> { (!w.move_locked).then_some(Self) } }
    }
}
mod interaction { pub fn target(_: &crate::World, _: usize, _: &()) -> Option<()> { Some(()) } }
#[derive(Default)] struct ScriptControls(bool);
impl ScriptControls { fn left_button_grabbed(&self, _: bool) -> bool { self.0 } }
#[derive(Default)] struct World { script_controls: ScriptControls, touch_blocked: bool, move_locked: bool }
impl World { fn hud_move_locked(&self, _: usize) -> bool { self.move_locked } }
#[derive(Default)] struct Lists { hud_view: Option<()> }
#[derive(Default)] struct Scene { hit: bool, move_hit: bool, lists: Lists }
impl Scene {
    fn hud_click_pick(&self, _: &World, _: (f32,f32)) -> Option<(usize,Vec3,Ray)> { self.hit.then_some((1,Vec3(1.),(Vec3(0.),Vec3(1.)))) }
    fn hud_move_pick(&self, _: &World, _: (f32,f32)) -> Option<usize> { self.move_hit.then_some(1) }
}
#[derive(Default)] struct Settings { twilight_mmo_interface: bool, media: () }
#[derive(Default)] struct Camera(bool);
impl Camera { fn mouselook(&self) -> bool { self.0 } }
#[derive(Default)] struct AltCursor(bool);
impl AltCursor { fn free(&self) -> bool { self.0 } }
#[derive(Default)] struct TwilightInput { hud_pointer_down: bool }
#[derive(Default)] struct Build { open: bool }
#[derive(Default)] struct Interactions { props: () }
#[derive(Default)] struct Media { build_mode: bool, takes_click: bool, presses: Vec<aurora_media::Modifiers>, releases: Vec<aurora_media::Modifiers> }
impl Media {
    fn unfocus(&mut self) {}
    fn on_click(&mut self, w: &World, _: &Scene, _: Ray, _: Option<f32>, _: &(), mods: aurora_media::Modifiers, _: bool, _: Option<usize>, _: &()) -> bool {
        if w.touch_blocked { return false; }
        if self.takes_click { self.presses.push(mods); true } else { false }
    }
    fn on_release(&mut self, mods: aurora_media::Modifiers) { self.releases.push(mods); }
}
#[derive(Default)] struct App {
    settings: Settings, camera: Camera, alt_cursor: AltCursor, twilight_input: TwilightInput,
    world: World, scene: Scene, media: Media, build: Build, interactions: Interactions,
    alt: bool, ctrl: bool, shift: bool, command: bool, left_down: bool, cursor_pos: (f32,f32),
    hud_drag: Option<build::hud_drag::HudDrag>, pointer_free: bool, hidden: bool, drag_requested: bool,
    script_presses: Vec<(u32,u32)>, world_picks: Vec<bool>, dispatched: usize, touches: usize,
}
impl App {
    fn twilight_pointer_free(&self) -> bool { self.pointer_free }
    fn huds_shown(&self) -> bool { !self.hidden }
    fn hud_drag_requested(&self) -> bool { self.drag_requested }
    fn script_click_down(&mut self, bits: (u32,u32)) { self.script_presses.push(bits); }
    fn click(&mut self, click: click_pick::Click) { let click_pick::Click::Gun {at_cursor} = click; self.world_picks.push(at_cursor); }
    fn activate_object_action(&mut self, _: (), _: usize, _: Vec3, _: Option<Ray>) {
        self.dispatched+=1;
        if !self.world.touch_blocked { self.touches+=1; }
    }
}
#[path = "../overlay/hud_pointer.rs"] mod hud_pointer;

fn first_person_hud() -> App {
    let mut a=App::default(); a.settings.twilight_mmo_interface=true; a.camera.0=true;
    a.alt=true; a.alt_cursor.0=true; a.scene.hit=true; a
}
#[test] fn alt_hud_click_wins_over_captured_weapon_controls() {
    for grabbed in [false,true] {
        let mut a=first_person_hud(); a.world.script_controls.0=grabbed; a.mouselook_press();
        assert_eq!(a.touches,1); assert!(a.left_down); assert!(a.script_presses.is_empty()); assert!(a.world_picks.is_empty());
    }
}
#[test] fn non_hud_and_hidden_hud_clicks_keep_script_controls() {
    for hidden in [false,true] { for captured in [false,true] {
        let mut a=first_person_hud(); a.scene.hit=hidden; a.hidden=hidden; a.world.script_controls.0=captured;
        a.mouselook_press(); assert_eq!(a.touches,0); assert_eq!(a.script_presses.len(),1);
        assert_eq!(a.world_picks.len(),usize::from(!captured));
    }}
}
#[test] fn captured_first_person_and_legacy_profile_keep_weapon_routing() {
    for legacy in [false,true] {
        let mut a=first_person_hud(); a.world.script_controls.0=true;
        if legacy {a.settings.twilight_mmo_interface=false;} else {a.alt_cursor.0=false;a.alt=false;}
        a.mouselook_press(); assert_eq!(a.script_presses,vec![(1,2)]); assert_eq!(a.touches,0);
    }
}
#[test] fn blocked_hud_is_consumed_and_uses_the_checked_dispatcher() {
    let mut a=first_person_hud(); a.world.touch_blocked=true; a.world.script_controls.0=true;
    a.mouselook_press(); assert_eq!(a.dispatched,1); assert_eq!(a.touches,0); assert!(a.script_presses.is_empty());
}
#[test] fn media_gets_matching_pointer_modifiers_through_release() {
    let mut a=first_person_hud(); a.media.takes_click=true; a.shift=true; a.command=true;
    a.mouselook_press(); assert_eq!(a.media.presses.len(),1); assert_eq!(a.touches,0);
    let mods=a.media.presses[0]; assert!(!mods.alt); assert!(mods.shift && mods.command);
    // Leave first person before releasing; the HUD gesture still owns its up.
    a.camera.0=false; a.alt_cursor.0=false; a.hud_pointer_release();
    assert_eq!(a.media.releases,vec![mods]); assert!(!a.twilight_input.hud_pointer_down);
}
#[test] fn alt_is_only_consumed_for_the_free_first_person_hud() {
    let mut a=first_person_hud(); assert!(!a.hud_media_modifiers(true).alt); assert!(a.hud_media_modifiers(false).alt);
    a.camera.0=false; assert!(a.hud_media_modifiers(true).alt);
    a.hud_pointer_press(false); assert_eq!(a.touches,0);
    a.alt=false; a.hud_pointer_press(false); assert_eq!(a.touches,1);
}
#[test] fn explicit_free_pointer_works_and_ctrl_build_and_drag_stay_tools() {
    let mut a=first_person_hud(); a.alt_cursor.0=false; a.alt=false; a.pointer_free=true;
    a.mouselook_press(); assert_eq!(a.touches,1);
    for build in [false,true] {
        let mut a=first_person_hud(); a.build.open=build; a.ctrl=!build;
        a.mouselook_press(); assert_eq!(a.touches,0); assert!(a.script_presses.is_empty());
    }
    let mut a=first_person_hud(); a.drag_requested=true; a.scene.move_hit=true; a.scene.lists.hud_view=Some(());
    a.mouselook_press(); assert!(a.hud_drag.is_some()); assert_eq!(a.touches,0); assert!(a.script_presses.is_empty());
}
