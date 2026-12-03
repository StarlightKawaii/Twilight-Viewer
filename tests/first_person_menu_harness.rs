//! The real first-person handler, with inert picking/window boundaries.
#![allow(dead_code)]
#[path = "../overlay/performance_alerts.rs"]
mod performance_alerts;
#[path = "../overlay/crowd_policy.rs"]
mod crowd_policy;
#[path = "../overlay/twilight_state.rs"]
mod state;
#[derive(Default)]
struct Settings {
    twilight_mmo_interface: bool,
}
struct Camera(bool);
impl Camera {
    fn mouselook(&self) -> bool {
        self.0
    }
}
struct AltCursor(bool);
impl AltCursor {
    fn free(&self) -> bool {
        self.0
    }
}
struct Size {
    width: u32,
    height: u32,
}
struct Window;
impl Window {
    fn inner_size(&self) -> Size {
        Size {
            width: 1200,
            height: 800,
        }
    }
}
struct Graphics {
    window: Window,
}
struct App {
    settings: Settings,
    camera: Camera,
    alt_cursor: AltCursor,
    twilight_input: state::TwilightInput,
    right_drag: bool,
    context_menu: Option<()>,
    cursor_pos: (f32, f32),
    gfx: Option<Graphics>,
    world: bool,
    free: bool,
    stops: usize,
    releases: usize,
    requests: Vec<(f32, f32)>,
    pick_pending: bool,
    zoom_ends: usize,
}
impl App {
    fn in_world(&self) -> bool {
        self.world
    }
    fn twilight_pointer_free(&self) -> bool {
        self.free || self.twilight_input.pointer_menu
    }
    fn twilight_stop_held_movement(&mut self) {
        self.stops += 1;
    }
    fn set_mouselook_grab(&mut self, on: bool) {
        assert!(!on);
        self.releases += 1;
    }
    fn open_context_menu(&mut self) {
        self.requests.push(self.cursor_pos);
        self.pick_pending = true;
    }
    fn end_mouselook_zoom(&mut self) -> bool {
        self.zoom_ends += 1;
        false
    }
}
#[path = "../overlay/first_person_menu.rs"]
mod actual_handler;
fn fixture() -> App {
    App {
        settings: Settings {
            twilight_mmo_interface: true,
        },
        camera: Camera(true),
        alt_cursor: AltCursor(false),
        twilight_input: Default::default(),
        right_drag: false,
        context_menu: None,
        cursor_pos: (47.0, 63.0),
        gfx: Some(Graphics { window: Window }),
        world: true,
        free: false,
        stops: 0,
        releases: 0,
        requests: Vec::new(),
        pick_pending: false,
        zoom_ends: 0,
    }
}
#[test]
fn captured_right_click_opens_once_on_release_at_the_crosshair() {
    let mut a = fixture();
    assert!(a.first_person_right_button(true, false));
    assert!(a.requests.is_empty());
    assert_eq!(a.twilight_input.right_menu_at, Some((600.0, 400.0)));
    assert!(a.twilight_input.pointer_menu);
    assert_eq!(a.stops, 1);
    assert_eq!(a.releases, 1);
    // macOS can restore its old system-cursor position over a toolbar.
    // The world press still owns the release and its original pick position.
    a.cursor_pos = (8.0, 8.0);
    assert!(a.first_person_right_button(false, true));
    assert_eq!(a.requests, vec![(600.0, 400.0)]);
    assert_eq!(a.cursor_pos, (8.0, 8.0));
    a.first_person_right_button(false, false);
    assert_eq!(a.requests.len(), 1);
}
#[test]
fn alt_and_free_pointer_clicks_keep_the_point_under_the_mouse() {
    for alt in [false, true] {
        let mut a = fixture();
        a.alt_cursor.0 = alt;
        a.free = !alt;
        a.first_person_right_button(true, false);
        a.cursor_pos = (20.0, 30.0);
        a.first_person_right_button(false, false);
        assert_eq!(a.requests, vec![(47.0, 63.0)]);
    }
}
#[test]
fn ui_right_clicks_never_create_a_world_pick_or_camera_drag() {
    let mut a = fixture();
    assert!(a.first_person_right_button(true, true));
    a.first_person_right_button(false, true);
    assert!(a.requests.is_empty());
    assert!(a.twilight_input.right_menu_at.is_none());
    assert!(!a.right_drag);
    assert_eq!(a.stops, 0);
    assert_eq!(a.releases, 0);
}
#[test]
fn existing_menus_receive_the_click_without_being_reopened() {
    let mut a = fixture();
    a.context_menu = Some(());
    a.first_person_right_button(true, false);
    a.first_person_right_button(false, false);
    assert!(a.requests.is_empty());
    assert_eq!(a.releases, 0);
}
#[test]
fn third_person_and_legacy_controls_keep_their_own_handler() {
    for legacy in [false, true] {
        let mut a = fixture();
        if legacy {
            a.settings.twilight_mmo_interface = false;
        } else {
            a.camera.0 = false;
        }
        assert!(!a.first_person_right_button(true, false));
        assert!(!a.first_person_right_button(false, false));
        assert!(a.requests.is_empty());
    }
}
#[test]
fn a_world_or_camera_change_cancels_the_owned_release() {
    for logout in [false, true] {
        let mut a = fixture();
        a.first_person_right_button(true, false);
        if logout {
            a.world = false;
        } else {
            a.camera.0 = false;
        }
        assert!(a.first_person_right_button(false, false));
        assert!(a.requests.is_empty());
        assert!(a.twilight_input.right_menu_at.is_none());
    }
}
#[test]
fn pointer_stays_free_during_the_press_pick_and_menu_then_can_recapture() {
    let mut a = fixture();
    a.first_person_right_button(true, false);
    assert!(a.twilight_input.context_pointer_busy(false, false));
    a.first_person_right_button(false, false);
    assert!(a.twilight_input.context_pointer_busy(false, a.pick_pending));
    a.pick_pending = false;
    a.context_menu = Some(());
    assert!(
        a.twilight_input
            .context_pointer_busy(a.context_menu.is_some(), false)
    );
    a.context_menu = None;
    assert!(!a.twilight_input.context_pointer_busy(false, false));
}

#[test]
fn modal_or_tool_preemption_cancels_the_press_before_its_consumed_release() {
    let mut a = fixture();
    a.first_person_right_button(true, false);
    a.twilight_input.cancel_right_menu(true);
    assert!(!a.twilight_input.context_pointer_busy(false, false));
    a.first_person_right_button(false, true);
    assert!(a.requests.is_empty());
    // A new click after Cancel works normally, with no leftover gesture.
    a.first_person_right_button(true, false);
    a.first_person_right_button(false, false);
    assert_eq!(a.requests.len(), 1);
}
