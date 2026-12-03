//! Memory headroom and driver limits, separate from FPS tuning.
use std::sync::{
    RwLock,
    atomic::{AtomicBool, Ordering},
};
#[derive(Clone, Copy, Debug)]
pub(crate) struct Limits {
    pub texture_mb: u32,
    pub msaa: u32,
    pub shadow: u32,
    pub probes: u32,
    pub enhanced: bool,
    pub rays: bool,
    pub photo_boost: bool,
    pub draw_distance: f32,
    pub avatars: u32,
}
impl Default for Limits {
    fn default() -> Self {
        Self::for_hardware(true, None, Some(8192), false)
    }
}
impl Limits {
    pub(crate) fn for_hardware(
        integrated: bool,
        vram: Option<u64>,
        ram: Option<u64>,
        rays: bool,
    ) -> Self {
        let ram = ram.filter(|r| *r > 0).unwrap_or(8192);
        let pool = if integrated {
            vram.filter(|v| *v > 0).unwrap_or(ram / 2).min(ram / 2)
        } else {
            vram.filter(|v| *v > 0).unwrap_or(2048)
        };
        // Dedicated VRAM does not compete with system RAM as unified memory
        // does. A capable 4/6 GiB PC must not inherit the shared-memory tier.
        let enhanced = if integrated {
            pool >= 8192 && ram >= 32768
        } else {
            pool >= 4096 && ram >= 8192
        };
        let texture_mb = (pool / 2).min(ram / 4).clamp(256, 16384) as u32;
        let (msaa, shadow, probes, draw_distance, avatars) = if !enhanced {
            (1, 1024, 32, 256.0, 12)
        } else if pool >= 12288 {
            (8, 4096, 256, 1024.0, 64)
        } else if pool >= 8192 {
            (8, 4096, 128, 768.0, 48)
        } else if pool >= 6144 {
            (4, 2048, 64, 512.0, 32)
        } else {
            (2, 2048, 64, 384.0, 24)
        };
        Self {
            texture_mb,
            msaa,
            shadow,
            probes,
            enhanced,
            rays: rays && enhanced && pool >= 6144,
            photo_boost: enhanced && pool >= 8192 && ram >= 16384,
            draw_distance,
            avatars,
        }
    }

    /// Memory can permit a setting that this adapter's texture formats do not.
    pub(crate) fn with_device_limits(mut self, samples: &[u32], texture_dimension: u32) -> Self {
        self.msaa = samples
            .iter()
            .copied()
            .filter(|&n| n <= self.msaa)
            .max()
            .unwrap_or(1);
        // The sun-shadow atlas is twice the per-cascade width.
        self.shadow = self.shadow.min(texture_dimension / 2);
        self
    }

    pub(crate) fn projector_shadows(&self) -> u8 {
        if self.enhanced {
            (self.probes / 16).clamp(2, 16) as u8
        } else {
            0
        }
    }
}

/// Native heap roles distinguish dedicated VRAM from a separate shared heap.
/// A unified heap is reported once, so it must not be added to video memory twice.
pub(crate) fn device_memory_mb(
    integrated: bool,
    video: Option<u64>,
    dedicated: Option<u64>,
    shared: Option<u64>,
) -> Option<u64> {
    let nonzero = |v: Option<u64>| v.filter(|&n| n > 0);
    if integrated {
        let total = dedicated.unwrap_or(0).saturating_add(shared.unwrap_or(0));
        (total > 0).then_some(total).or_else(|| nonzero(video))
    } else {
        nonzero(dedicated).or_else(|| nonzero(video))
    }
}
static LIMITS: RwLock<Option<Limits>> = RwLock::new(None);
static DEVICE: RwLock<Option<String>> = RwLock::new(None);
static LOCKED: AtomicBool = AtomicBool::new(false);
fn active() -> bool {
    LOCKED.load(Ordering::Relaxed) || LIMITS.read().unwrap_or_else(|p| p.into_inner()).is_some()
}
pub(crate) fn configure(limits: Limits) {
    *LIMITS.write().unwrap_or_else(|p| p.into_inner()) = Some(limits);
}
pub(crate) fn configure_device(limits: Limits, device: &str) {
    let mut previous = DEVICE.write().unwrap_or_else(|p| p.into_inner());
    if previous.as_deref().is_some_and(|old| old != device) {
        LOCKED.store(false, Ordering::Relaxed);
    }
    *previous = Some(device.to_owned());
    configure(limits);
}
/// A legacy lock without an identity stays conservative until it is bound.
/// A recorded fault on one adapter must not lock a different adapter forever.
pub(crate) fn saved_lock_applies(locked: bool, previous: &str, device: &str) -> bool {
    locked && (previous.is_empty() || previous == device)
}
pub(crate) fn current() -> Limits {
    let mut l = LIMITS
        .read()
        .unwrap_or_else(|p| p.into_inner())
        .unwrap_or_default();
    if LOCKED.load(Ordering::Relaxed) {
        l.enhanced = false;
        l.rays = false;
        l.photo_boost = false;
        l.msaa = 1;
        l.shadow = 1024;
        l.probes = 16;
        l.texture_mb = l.texture_mb.min(1024);
        l.draw_distance = l.draw_distance.min(128.0);
        l.avatars = l.avatars.min(8);
    }
    l
}
pub(crate) fn lockdown() {
    LOCKED.store(true, Ordering::Relaxed);
}
pub(crate) fn effects_allowed() -> bool {
    !active() || current().enhanced
}
pub(crate) fn order_allowed(order: u8) -> bool {
    !active() || order == 0 || current().enhanced
}
pub(crate) fn texture_budget(mb: u64) -> u64 {
    if active() {
        mb.min(u64::from(current().texture_mb))
    } else {
        mb
    }
}
/// Preferences, presets, saved profiles and restored photo settings share this gate.
pub(crate) fn sanitize(s: &mut crate::settings::Settings) -> bool {
    // Startup can ask for a frame before the adapter has been opened. Do not
    // overwrite saved choices using the unknown-device fallback in that case.
    if !active() {
        return false;
    }
    let l = current();
    let mut changed = false;
    macro_rules! put {
        ($field:ident,$value:expr) => {{
            let value = $value;
            if s.$field != value {
                s.$field = value;
                changed = true;
            }
        }};
    }
    put!(
        texture_budget_mb,
        s.texture_budget_mb.clamp(256, l.texture_mb)
    );
    let aa = match s.antialiasing {
        4 if l.msaa < 8 => {
            if l.msaa >= 4 {
                3
            } else if l.msaa >= 2 {
                2
            } else {
                1
            }
        }
        3 if l.msaa < 4 => {
            if l.msaa >= 2 {
                2
            } else {
                1
            }
        }
        2 if l.msaa < 2 => 1,
        other => other,
    };
    put!(antialiasing, aa);
    put!(
        shadow_quality,
        s.shadow_quality.min(if l.shadow >= 4096 {
            4
        } else if l.shadow >= 2048 {
            3
        } else if l.shadow >= 1024 {
            1
        } else {
            0
        })
    );
    put!(probe_count, s.probe_count.min(l.probes));
    put!(
        projector_shadow_limit,
        s.projector_shadow_limit.min(l.projector_shadows().max(1))
    );
    put!(
        draw_distance,
        if s.draw_distance.is_finite() {
            s.draw_distance.min(l.draw_distance)
        } else {
            64.0
        }
    );
    put!(max_avatars, s.max_avatars.min(l.avatars));
    if !l.enhanced {
        put!(twilight_visual_effects, false);
        put!(blend_order, 0);
        put!(screen_indirect_light, false);
        put!(soft_shadows, false);
        put!(contact_shadows, false);
        put!(ssr, false);
        put!(water_reflections, s.water_reflections.min(1));
        put!(mirrors, s.mirrors.min(1));
    }
    if !l.rays && s.ray_tracing != crate::settings::RayTracingSettings::OFF {
        s.ray_tracing = crate::settings::RayTracingSettings::OFF;
        changed = true;
    }
    if !l.photo_boost && s.snapshot.quality {
        s.snapshot.quality = false;
        changed = true;
    }
    // Recovery stays available; a failed device always returns with safe settings.
    put!(gpu_recovery, true);
    changed
}
/// Clamp before the photo override records its applied values. Otherwise a
/// later safety clamp looks like a manual edit and overwrites the saved baseline.
pub(crate) fn sanitize_photo(s: &mut crate::settings::Settings) {
    if active() {
        sanitize(s);
    }
}
/// Final effective settings, including photo-light overrides, are bounded too.
pub(crate) fn render(mut s: aurora_render::RenderSettings) -> aurora_render::RenderSettings {
    use aurora_render::{AntiAliasing, RayTracing};
    if !active() {
        return s;
    }
    let l = current();
    if let AntiAliasing::Msaa(n) = s.aa
        && n > l.msaa
    {
        s.aa = if l.msaa <= 1 {
            AntiAliasing::Fxaa
        } else {
            AntiAliasing::Msaa(l.msaa)
        };
    }
    s.shadow_resolution = s.shadow_resolution.min(l.shadow);
    s.probe_slots = s.probe_slots.min(l.probes);
    s.projector_shadow_limit = s.projector_shadow_limit.min(l.projector_shadows());
    if !l.enhanced {
        s.water_effects.enabled = false;
        s.screen_indirect = false;
        s.contact_shadows = false;
        s.soft_shadows = false;
        s.ssr = false;
        s.oit = false;
        s.water_reflection_scale = s.water_reflection_scale.min(0.25);
        s.mirror_scale = s.mirror_scale.min(0.25);
    }
    if !l.rays {
        s.ray_tracing = RayTracing::default();
    }
    s
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shared_memory_leaves_room_for_the_system() {
        let l = Limits::for_hardware(true, Some(16384), Some(16384), false);
        assert_eq!(l.texture_mb, 4096);
        assert!(!l.enhanced && !l.rays && !l.photo_boost);
        assert_eq!(l.msaa, 1);
    }
    #[test]
    fn unknown_hardware_is_not_unlimited() {
        let l = Limits::for_hardware(false, None, None, false);
        assert_eq!(l.texture_mb, 1024);
        assert!(!l.enhanced);
    }
    #[test]
    fn a_large_supported_device_keeps_bounded_advanced_modes() {
        let l = Limits::for_hardware(false, Some(12288), Some(32768), true);
        assert!(l.enhanced && l.rays);
        assert_eq!(l.texture_mb, 6144);
        assert_eq!(l.msaa, 8);
    }

    #[test]
    fn dedicated_memory_tiers_scale_without_the_unified_ram_requirement() {
        let six = Limits::for_hardware(false, Some(6144), Some(16384), true);
        assert!(six.enhanced && six.rays);
        let eight = Limits::for_hardware(false, Some(8192), Some(65536), true);
        assert_eq!(
            (eight.texture_mb, eight.shadow, eight.probes),
            (4096, 4096, 128)
        );
        let large = Limits::for_hardware(false, Some(24576), Some(65536), true);
        assert_eq!((large.texture_mb, large.probes), (12288, 256));
        assert!(large.draw_distance > eight.draw_distance);
        assert!(!Limits::for_hardware(false, Some(24576), Some(65536), false).rays);
    }

    #[test]
    fn physical_sample_and_texture_limits_still_win() {
        let l = Limits::for_hardware(false, Some(24576), Some(65536), true)
            .with_device_limits(&[2, 4], 4096);
        assert_eq!((l.msaa, l.shadow), (4, 2048));
        assert_eq!(l.with_device_limits(&[], 2048).msaa, 1);
    }

    #[test]
    fn dedicated_vram_never_includes_pc_shared_system_memory() {
        assert_eq!(
            device_memory_mb(false, Some(8192), Some(8192), Some(32768)),
            Some(8192)
        );
        assert_eq!(
            device_memory_mb(true, Some(512), Some(512), Some(15872)),
            Some(16384)
        );
        assert_eq!(
            device_memory_mb(true, Some(12288), None, Some(12288)),
            Some(12288)
        );
        assert_eq!(device_memory_mb(false, None, None, None), None);
    }

    #[test]
    fn a_saved_fault_is_scoped_to_the_adapter_that_faulted() {
        assert!(saved_lock_applies(
            true,
            "Metal:Apple GPU",
            "Metal:Apple GPU"
        ));
        assert!(!saved_lock_applies(
            true,
            "Metal:Apple GPU",
            "Vulkan:Dedicated GPU"
        ));
        assert!(saved_lock_applies(true, "", "Vulkan:Dedicated GPU"));
        assert!(!saved_lock_applies(false, "", "Vulkan:Dedicated GPU"));
    }
}
