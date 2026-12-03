//! Regressions for settings that persist and actions that only run on a click.
use crate::{
    graphics_presets::Preset,
    settings::{FloatingTextBackground, Settings},
};

#[test]
fn twilight_preferences_hover_opacity_preserves_old_settings_and_round_trips() {
    let old: Settings = serde_json::from_str("{}").unwrap();
    assert_eq!(old.floating_text_opacity, 1.0);
    let s = Settings {
        floating_text_opacity: 0.37,
        ..old
    };
    let restored: Settings = serde_json::from_value(serde_json::to_value(s).unwrap()).unwrap();
    assert_eq!(restored.floating_text_opacity, 0.37);
    let bad = Settings {
        floating_text_opacity: f32::NAN,
        ..Settings::default()
    }
    .sanitized();
    assert_eq!(bad.floating_text_opacity, 1.0);
    let high = Settings {
        floating_text_opacity: 2.0,
        ..Settings::default()
    }
    .sanitized();
    assert_eq!(high.floating_text_opacity, 1.0);
}

#[test]
fn twilight_preferences_hover_highlight_respects_user_transparency() {
    let mut s = Settings {
        floating_text_opacity: 0.0,
        floating_text_background: FloatingTextBackground::All,
        ..Settings::default()
    };
    for highlight in [true, false] {
        assert_eq!(
            crate::ui::hud::floating_text_background(&s, highlight, 0.5, [255; 4])
                .unwrap()
                .a(),
            0
        );
    }
    s.floating_text_opacity = 0.5;
    assert_eq!(
        crate::ui::hud::floating_text_background(&s, true, 1.0, [255; 4])
            .unwrap()
            .a(),
        128
    );
}

#[test]
fn twilight_preferences_recommendation_preserves_unrelated_preferences() {
    for (integrated, vram, ram) in [
        (true, Some(8192), Some(16384)),
        (false, Some(8192), Some(65536)),
        (false, Some(1024), Some(4096)),
    ] {
        let mut s = Settings {
            glow: false,
            window_opacity_active: 0.42,
            conversations_opacity: 0.31,
            floating_text_opacity: 0.27,
            ..Settings::default()
        };
        let level = Preset::for_machine(integrated, vram, ram);
        level.apply_recommended(&mut s);
        assert!(!s.glow);
        assert_eq!(s.window_opacity_active, 0.42);
        assert_eq!(s.conversations_opacity, 0.31);
        assert_eq!(s.floating_text_opacity, 0.27);
        assert_eq!(s.weather.quality, level.weather_quality());
        assert!(s.graphics_saved_active.is_none());
    }
}

#[test]
fn twilight_recommendation_keeps_the_dedicated_gpu_preset() {
    let mut s = Settings::default();
    let level = Preset::for_machine(false, Some(8192), Some(65536));
    assert_eq!(level, Preset::High);
    let expected = level.values();
    level.apply_recommended(&mut s);
    assert_eq!(s.draw_distance, expected.draw_distance);
    assert_eq!(s.max_avatars, expected.max_avatars);
    assert_eq!(s.shadow_quality, expected.shadow_quality);
    assert_eq!(s.reflection_probes, expected.reflection_probes);
    assert_eq!(s.antialiasing, expected.antialiasing);
    assert_eq!(s.lod_factor, 4.0);
}
