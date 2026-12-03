#![allow(dead_code)]
mod settings {
    #[derive(Default)]
    pub struct Settings {
        pub glow: bool,
        pub lod_factor: f32,
        pub draw_distance: f32,
        pub max_avatars: u32,
        pub shadow_quality: u8,
        pub reflection_probes: u8,
        pub antialiasing: u8,
        pub max_complexity: u32,
        pub shadows: bool,
        pub projector_shadows: bool,
        pub probe_count: u32,
    }
}
use settings::Settings;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Preset {
    Potato,
    Low,
    Medium,
    High,
    Deluxe,
}
mod mac_mid_high {
    pub fn apply(s: &mut super::Settings) {
        s.max_avatars = 9;
    }
}
include!(env!("TWILIGHT_RECOMMENDED_IMPL"));
impl Preset {
    // Sentinel values represent a preset already chosen for this GPU. The
    // recommendation wrapper must preserve them instead of copying one profile.
    fn apply(self, s: &mut Settings) {
        s.draw_distance = 192.0;
        s.max_avatars = 17;
        s.shadow_quality = 3;
        s.reflection_probes = 2;
        s.antialiasing = 6;
        s.lod_factor = 2.0;
    }
}
#[test]
fn a_dedicated_gpu_keeps_its_selected_preset_and_high_scene_detail() {
    let mut s = Settings {
        glow: false,
        lod_factor: 1.0,
        draw_distance: 32.0,
        max_avatars: 3,
        shadow_quality: 0,
        reflection_probes: 0,
        antialiasing: 0,
        ..Default::default()
    };
    let level = Preset::for_machine(false, Some(8192), Some(65536));
    assert_eq!(level, Preset::High);
    level.apply_recommended(&mut s);
    assert_eq!(
        (
            s.draw_distance,
            s.max_avatars,
            s.shadow_quality,
            s.reflection_probes,
            s.antialiasing
        ),
        (192.0, 17, 3, 2, 6)
    );
    assert_eq!(s.lod_factor, 4.0);
    assert!(!s.glow);
}
#[test]
fn constrained_hardware_still_gets_a_lower_starting_preset() {
    assert_eq!(
        Preset::for_machine(true, Some(12288), Some(16384)),
        Preset::Medium
    );
    assert_eq!(
        Preset::for_machine(false, Some(1024), Some(4096)),
        Preset::Low
    );
}
#[test]
fn a_larger_shared_gpu_is_not_treated_as_the_small_mac_profile() {
    assert_eq!(
        Preset::for_machine(true, Some(12288), Some(32768)),
        Preset::High
    );
}
