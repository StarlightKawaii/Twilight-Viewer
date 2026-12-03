#![allow(dead_code)]
mod settings {
    #[derive(PartialEq)]
    pub struct RayTracingSettings(pub bool);
    impl RayTracingSettings {
        pub const OFF: Self = Self(false);
    }
    pub struct Snapshot {
        pub quality: bool,
    }
    pub struct Settings {
        pub twilight_visual_effects: bool,
        pub texture_budget_mb: u32,
        pub antialiasing: u8,
        pub shadow_quality: u8,
        pub probe_count: u32,
        pub projector_shadow_limit: u8,
        pub draw_distance: f32,
        pub max_avatars: u32,
        pub blend_order: u8,
        pub screen_indirect_light: bool,
        pub soft_shadows: bool,
        pub contact_shadows: bool,
        pub ssr: bool,
        pub water_reflections: u8,
        pub mirrors: u8,
        pub ray_tracing: RayTracingSettings,
        pub snapshot: Snapshot,
        pub gpu_recovery: bool,
    }
}
#[path = "../overlay/graphics_safety.rs"]
mod graphics_safety;
#[test]
fn unsafe_choices_are_bounded_before_render_and_recovery_locks_them() {
    use graphics_safety::*;
    let mut s = settings::Settings {
        twilight_visual_effects: true,
        texture_budget_mb: 32768,
        antialiasing: 4,
        shadow_quality: 4,
        probe_count: 256,
        projector_shadow_limit: 16,
        draw_distance: 1024.0,
        max_avatars: 100,
        blend_order: 4,
        screen_indirect_light: true,
        soft_shadows: true,
        contact_shadows: true,
        ssr: true,
        water_reflections: 4,
        mirrors: 4,
        ray_tracing: settings::RayTracingSettings(true),
        snapshot: settings::Snapshot { quality: true },
        gpu_recovery: false,
    };
    assert!(
        !sanitize(&mut s),
        "saved choices must wait for actual device detection"
    );
    assert!(s.twilight_visual_effects && s.snapshot.quality);
    configure_device(
        Limits::for_hardware(true, Some(16384), Some(16384), false),
        "shared",
    );
    assert!(sanitize(&mut s));
    assert_eq!(s.texture_budget_mb, 4096);
    assert_eq!(s.antialiasing, 1);
    assert_eq!(s.blend_order, 0);
    assert!(!s.ray_tracing.0 && !s.snapshot.quality);
    assert!(s.gpu_recovery);
    assert_eq!(s.max_avatars, 12);
    assert!(!sanitize(&mut s), "accepted settings stay stable");
    assert_eq!(texture_budget(32768), 4096);
    let r = aurora_render::RenderSettings {
        aa: aurora_render::AntiAliasing::Msaa(8),
        shadow_resolution: 4096,
        probe_slots: 256,
        oit: true,
        screen_indirect: true,
        soft_shadows: true,
        ray_tracing: aurora_render::RayTracing {
            shadows: true,
            lights: true,
            indirect: true,
            reflections: true,
        },
        ..Default::default()
    };
    let safe = render(r);
    assert_eq!(safe.aa, aurora_render::AntiAliasing::Fxaa);
    assert_eq!(safe.shadow_resolution, 1024);
    assert_eq!(safe.probe_slots, 32);
    assert!(!safe.oit && !safe.ray_tracing.shadows && !safe.screen_indirect);
    configure(Limits::for_hardware(false, Some(12288), Some(32768), true));
    assert!(order_allowed(4));
    assert!(render(r).ray_tracing.shadows);
    assert_eq!(render(r).aa, aurora_render::AntiAliasing::Msaa(8));
    assert_eq!(render(r).shadow_resolution, 4096);
    assert_eq!(render(r).probe_slots, 256);
    let mut s = settings::Settings {
        snapshot: settings::Snapshot { quality: true },
        ..s
    };
    s.antialiasing = 4;
    s.shadow_quality = 4;
    s.probe_count = 128;
    s.soft_shadows = true;
    s.ssr = true;
    s.ray_tracing = settings::RayTracingSettings(true);
    configure(Limits::for_hardware(false, Some(8192), Some(65536), true));
    sanitize(&mut s);
    assert_eq!(
        (s.antialiasing, s.shadow_quality, s.probe_count),
        (4, 4, 128)
    );
    assert!(s.soft_shadows && s.ssr && s.ray_tracing.0 && s.snapshot.quality);
    configure(
        Limits::for_hardware(false, Some(8192), Some(65536), true)
            .with_device_limits(&[2, 4], 4096),
    );
    sanitize(&mut s);
    assert_eq!((s.antialiasing, s.shadow_quality), (3, 3));
    lockdown();
    assert!(!order_allowed(4));
    assert!(!current().rays);
    assert_eq!(texture_budget(32768), 1024);
    assert!(!render(r).ray_tracing.shadows);
    configure_device(
        Limits::for_hardware(false, Some(24576), Some(65536), true),
        "shared",
    );
    assert!(
        !current().enhanced,
        "the same adapter keeps its recovery lock"
    );
    configure_device(
        Limits::for_hardware(false, Some(24576), Some(65536), true),
        "dedicated",
    );
    assert!(
        current().enhanced && current().rays,
        "a different adapter uses its own detected limits"
    );
}
