//! Actual camera-eye hook and settings, with inert avatar state; no grid or GPU.
#![allow(dead_code)]
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};
const DEFAULT_FOV: f32 = std::f32::consts::FRAC_PI_3;
const HEAD_HEIGHT: f32 = 1.6;
#[path = "../overlay/first_person_position.rs"]
mod twilight_first_person_position;
include!(env!("TWILIGHT_CAMERA_TYPES"));
include!(env!("TWILIGHT_POSITION_RESET"));
#[derive(Clone, Debug, PartialEq)]
struct AgentState {
    yaw: f32,
    pitch: f32,
    ground_sit: bool,
}
impl AgentState {
    fn forward(&self) -> Vec3 {
        Vec3::new(self.yaw.cos(), self.yaw.sin(), 0.0)
    }
}
struct Avatar {
    render_root: Vec3,
    render_rotation: Quat,
    root: Vec3,
    rotation: Option<Quat>,
    position: Vec3,
}
struct Rlva {
    preset_locked: bool,
}
struct Camera {
    avatar: Avatar,
    rlva: Rlva,
    vr_mode: Option<()>,
    fixed_view: Option<()>,
}
impl Camera {
    fn frame_rotation(&self, agent: &AgentState) -> Quat {
        Quat::from_rotation_z(agent.yaw) * Quat::from_rotation_y(agent.pitch)
    }
}
include!(env!("TWILIGHT_POSITION_HOOK"));
fn setup() -> (Camera, AgentState, CameraSettings) {
    (
        Camera {
            avatar: Avatar {
                render_root: Vec3::new(100.0, 20.0, 3.0),
                render_rotation: Quat::IDENTITY,
                root: Vec3::new(100.0, 20.0, 3.0),
                rotation: None,
                position: Vec3::new(100.0, 20.0, 3.0),
            },
            rlva: Rlva {
                preset_locked: false,
            },
            vr_mode: None,
            fixed_view: None,
        },
        AgentState {
            yaw: 0.0,
            pitch: 0.0,
            ground_sit: false,
        },
        CameraSettings::default(),
    )
}
#[test]
fn old_settings_keep_native_eyes_and_choices_survive_reload_and_reset() {
    let old: CameraSettings = serde_json::from_str("{}").unwrap();
    assert_eq!(
        (
            old.twilight_first_person_forward_cm,
            old.twilight_first_person_height_cm
        ),
        (0.0, 0.0)
    );
    let (camera, agent, mut settings) = setup();
    let eyes = Some(Vec3::new(0.1, 0.02, 1.5));
    assert_eq!(
        camera.twilight_first_person_eye(&agent, &settings, eyes),
        camera.mouselook_eye(&agent, &settings, eyes)
    );
    settings.twilight_first_person_forward_cm = 12.0;
    settings.twilight_first_person_height_cm = -6.0;
    settings.show_avatar_in_mouselook = false;
    let mut loaded: CameraSettings =
        serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
    assert_eq!(
        (
            loaded.twilight_first_person_forward_cm,
            loaded.twilight_first_person_height_cm
        ),
        (12.0, -6.0)
    );
    assert!(loaded.twilight_reset_first_person_position());
    assert!(!loaded.twilight_reset_first_person_position());
    assert!(
        !loaded.show_avatar_in_mouselook,
        "position reset preserves the body choice"
    );
    assert_eq!(loaded.mouselook_follow_eyes, settings.mouselook_follow_eyes);
    assert_eq!(
        camera.twilight_first_person_eye(&agent, &loaded, eyes),
        camera.mouselook_eye(&agent, &loaded, eyes)
    );
}
#[test]
fn position_moves_the_eye_without_moving_the_avatar_or_changing_aim() {
    let (camera, mut agent, mut settings) = setup();
    settings.twilight_first_person_forward_cm = 10.0;
    settings.twilight_first_person_height_cm = -5.0;
    let eyes = Some(Vec3::new(0.12, 0.0, 1.6));
    for yaw in [0.0, std::f32::consts::FRAC_PI_2, 3.0] {
        for pitch in [-1.5, 0.0, 1.5] {
            agent.yaw = yaw;
            agent.pitch = pitch;
            let saved = agent.clone();
            let base = camera.mouselook_eye(&agent, &settings, eyes);
            let shifted = camera.twilight_first_person_eye(&agent, &settings, eyes);
            assert!(shifted.abs_diff_eq(base + agent.forward() * 0.1 - Vec3::Z * 0.05, 0.0001));
            assert_eq!(
                agent, saved,
                "camera fit cannot change the avatar's movement or aim"
            );
        }
    }
}
#[test]
fn vr_fixed_views_and_camera_locks_keep_native_eye_placement() {
    let (mut camera, agent, mut settings) = setup();
    settings.twilight_first_person_forward_cm = 30.0;
    settings.twilight_first_person_height_cm = 30.0;
    for (vr, fixed, locked) in [
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        camera.vr_mode = vr.then_some(());
        camera.fixed_view = fixed.then_some(());
        camera.rlva.preset_locked = locked;
        let eyes = Some(Vec3::new(0.12, 0.0, 1.6));
        assert_eq!(
            camera.twilight_first_person_eye(&agent, &settings, eyes),
            camera.mouselook_eye(&agent, &settings, eyes)
        );
    }
}
#[test]
fn bad_or_extreme_values_are_bounded_before_reaching_the_camera() {
    use twilight_first_person_position::adjust;
    let eye = Vec3::new(4.0, 5.0, 6.0);
    assert_eq!(adjust(eye, Vec3::X, f32::NAN, f32::INFINITY, true), eye);
    assert!(
        adjust(eye, Vec3::X, 1e20, -1e20, true).abs_diff_eq(eye + Vec3::new(0.3, 0.0, -0.3), 1e-6)
    );
    assert!(adjust(eye, Vec3::splat(f32::NAN), 10.0, 10.0, true).is_finite());
}
