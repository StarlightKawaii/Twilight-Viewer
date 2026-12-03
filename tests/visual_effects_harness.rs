//! Exercise the real effects gate with inert renderer/settings boundaries.
extern crate self as aurora_render;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AoMethod {
    Legacy,
    Gtao { quality: u8 },
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RayTracing {
    pub shadows: bool,
    pub lights: bool,
    pub indirect: bool,
    pub reflections: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterEffects {
    pub enabled: bool,
    pub quality: u8,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderSettings {
    pub ao_method: AoMethod,
    pub screen_indirect: bool,
    pub contact_shadows: bool,
    pub soft_shadows: bool,
    pub specular_aa: bool,
    pub ray_tracing: RayTracing,
    pub water_effects: WaterEffects,
    pub oit: bool,
    // Ordinary quality choices must survive the enhanced-effects gate.
    pub ssao: u8,
    pub shadow_resolution: u32,
    pub ssr: bool,
    pub render_scale_percent: u32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct WaterChoice(WaterEffects);
impl WaterChoice {
    fn render(&self) -> WaterEffects {
        self.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Settings {
    twilight_visual_effects: bool,
    blend_order: u8,
    water_effects: WaterChoice,
}
#[path = "../overlay/twilight_visual_effects.rs"]
mod policy;

fn chosen() -> (Settings, RenderSettings) {
    let water = WaterEffects {
        enabled: true,
        quality: 3,
    };
    (
        Settings {
            twilight_visual_effects: false,
            blend_order: 4,
            water_effects: WaterChoice(water),
        },
        RenderSettings {
            ao_method: AoMethod::Gtao { quality: 3 },
            screen_indirect: true,
            contact_shadows: true,
            soft_shadows: true,
            specular_aa: true,
            ray_tracing: RayTracing {
                shadows: true,
                lights: true,
                indirect: true,
                reflections: true,
            },
            water_effects: water,
            oit: true,
            ssao: 2,
            shadow_resolution: 2048,
            ssr: true,
            render_scale_percent: 75,
        },
    )
}

#[test]
fn disabling_extras_stops_expensive_paths_and_keeps_standard_quality() {
    let (settings, request) = chosen();
    let draw = settings.twilight_render_effects(request);
    assert_eq!(draw.ao_method, request.ao_method);
    assert!(!draw.screen_indirect && !draw.contact_shadows && !draw.soft_shadows);
    assert_eq!(draw.specular_aa, request.specular_aa);
    assert_eq!(draw.ray_tracing, RayTracing::default());
    assert!(!draw.water_effects.enabled && !draw.oit);
    assert_eq!(
        (
            draw.ssao,
            draw.shadow_resolution,
            draw.ssr,
            draw.render_scale_percent
        ),
        (
            request.ssao,
            request.shadow_resolution,
            request.ssr,
            request.render_scale_percent
        )
    );
}

#[test]
fn enabling_then_disabling_restores_choices_without_overwriting_them() {
    let (mut settings, request) = chosen();
    let original = settings;
    settings.twilight_render_effects(request);
    assert_eq!(settings, original);
    settings.twilight_visual_effects = true;
    assert_eq!(settings.twilight_render_effects(request), request);
    settings.twilight_visual_effects = false;
    assert_eq!(settings, original);
    assert!(!settings.twilight_render_effects(request).contact_shadows);
}

#[test]
fn every_transparency_choice_returns_to_the_standard_path_while_off() {
    let (mut settings, _) = chosen();
    for order in 0..=5 {
        settings.blend_order = order;
        assert_eq!(settings.twilight_blend_order(), 0);
        settings.twilight_visual_effects = true;
        assert_eq!(settings.twilight_blend_order(), order);
        settings.twilight_visual_effects = false;
    }
}

#[test]
fn scene_water_contacts_and_the_renderer_share_the_same_gate() {
    let (mut settings, request) = chosen();
    assert_eq!(
        settings.twilight_water_effects(),
        settings.twilight_render_effects(request).water_effects
    );
    settings.twilight_visual_effects = true;
    assert_eq!(settings.twilight_water_effects(), request.water_effects);
    settings.water_effects.0.enabled = false;
    assert!(!settings.twilight_water_effects().enabled);
}

#[test]
fn enhancements_stay_individually_optional() {
    let (mut settings, _) = chosen();
    assert!(!settings.twilight_effect(true));
    settings.twilight_visual_effects = true;
    assert!(settings.twilight_effect(true));
    assert!(!settings.twilight_effect(false));
}

// This gate test assumes a supported device; hardware limits have their own harness.
mod graphics_safety {pub fn order_allowed(_:u8)->bool{true} pub fn effects_allowed()->bool{true}}
