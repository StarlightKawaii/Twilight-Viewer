//! Resolve optional local effects without rewriting the user's saved choices.
use super::Settings;

impl Settings {
    pub(crate) fn twilight_effect(&self, chosen: bool) -> bool {
        self.twilight_visual_effects && chosen
    }

    /// The standard sorted transparency path is used while extras are off.
    pub(crate) fn twilight_blend_order(&self) -> u8 {
        if self.twilight_visual_effects {
            self.blend_order
        } else {
            0
        }
    }

    pub(crate) fn twilight_water_effects(&self) -> aurora_render::WaterEffects {
        let mut water = self.water_effects.render();
        water.enabled = self.twilight_effect(water.enabled);
        water
    }

    pub(super) fn twilight_render_effects(
        &self,
        mut out: aurora_render::RenderSettings,
    ) -> aurora_render::RenderSettings {
        if !self.twilight_visual_effects {
            // Keep ordinary AO, PBR, mapped shadows, reflections and AA.
            // Gate extra rendering passes and expensive transparency only.
            out.screen_indirect = false;
            out.contact_shadows = false;
            out.soft_shadows = false;
            out.ray_tracing = aurora_render::RayTracing::default();
            out.water_effects.enabled = false;
            out.oit = false;
        }
        out
    }
}
