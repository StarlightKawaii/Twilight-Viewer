//! Real pipeline descriptors and declarations, without opening a device.
#![allow(dead_code)]
const HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
include!(env!("TWILIGHT_ALPHA_DESCRIPTORS"));

#[derive(PartialEq)]
enum BlendDiscard { Early, Late }

#[test]
fn compatible_alpha_descriptors_match_the_native_depth_and_blend_contract() {
    // Pipeline factories are inert. The actual descriptors, base defaults,
    // blend equation and each overridden field come from renderer.rs.
    struct Captured {
        depth_write: bool,
        depth_compare: wgpu::CompareFunction,
        blend: Option<wgpu::BlendState>,
        constants: Vec<(String, f64)>,
    }
    // Like the real pipeline factory, consume temporary borrowed constants
    // immediately and keep an owned snapshot rather than a dangling borrow.
    fn keep(d: PipeDesc<'_>) -> Captured {
        Captured { depth_write: d.depth_write, depth_compare: d.depth_compare,
            blend: d.blend, constants: d.constants.iter().map(|(k, v)| (k.to_string(), *v)).collect() }
    }
    let pipe = keep;
    let sided_pipe = keep;
    let samples = 1;
    let surface_format = wgpu::TextureFormat::Bgra8UnormSrgb;
    let hud_constants: [( &str, f64); 0] = [];
    let blend_discard = BlendDiscard::Early;
    let (blend_depth, blend, blend_under, refl_blend_rigged, hud_blend, blend_under_depth_ss) = include!(env!("TWILIGHT_ALPHA_PIPELINES"));
    assert!(blend_depth.depth_write);
    assert_eq!(blend_depth.depth_compare, wgpu::CompareFunction::GreaterEqual);
    assert!(!blend.depth_write);
    assert_eq!(blend.depth_compare, wgpu::CompareFunction::GreaterEqual);
    assert!(blend_under.depth_write);
    assert_eq!(blend_under.depth_compare, wgpu::CompareFunction::GreaterEqual);
    assert!(refl_blend_rigged.depth_write);
    assert_eq!(refl_blend_rigged.depth_compare, wgpu::CompareFunction::GreaterEqual);
    assert!(hud_blend.depth_write, "HUDs use the native pre-water depth-writing rule");
    assert_eq!(hud_blend.depth_compare, wgpu::CompareFunction::GreaterEqual);
    let equation = blend_depth.blend.unwrap();
    // The shader emits premultiplied RGB: this is the source-alpha over
    // equation, with the native separate destination-glow suppression.
    assert_eq!(equation.color.src_factor, wgpu::BlendFactor::One);
    assert_eq!(equation.color.dst_factor, wgpu::BlendFactor::OneMinusSrcAlpha);
    assert_eq!(equation.alpha.src_factor, wgpu::BlendFactor::Zero);
    assert_eq!(equation.alpha.dst_factor, wgpu::BlendFactor::OneMinusSrcAlpha);
    assert!(blend_under_depth_ss.constants.iter().any(|(key, value)| key == "DEPTH_CONTACT_ALPHA" && *value == 0.004));
}
