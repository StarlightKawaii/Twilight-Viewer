//! Transient blend classification for local loading mist. The creator's
//! material and alpha fields are never changed, so updates during loading
//! and switching the effect off both restore the current correct pass.
use super::*;

pub(super) fn face_enabled(enabled: bool, textures: &textures::TextureStreamer, renderer: &Renderer, face: &FaceDraw) -> bool {
    if !enabled { return false; }
    let mode = renderer.records.get(face.record).map_or(0, |r| r.rez[1] & 0xff);
    let effect = mode != aurora_render::rez_mode::NONE && mode != aurora_render::rez_mode::GLINT;
    effect || (!face.tex_id.is_nil() && !textures.is_settled(&face.tex_id))
}

impl Scene {
    pub fn set_twilight_mist(&mut self, renderer: &mut Renderer, enabled: bool) {
        if self.twilight_mist_enabled == enabled { return; }
        self.twilight_mist_enabled = enabled;
        // Only a setting transition walks the slot users. Texture arrival
        // and fade completion use the existing per-slot index afterwards.
        let mut slots: Vec<u32> = self.slot_users.iter().map(|&(slot, _)| slot).collect();
        slots.sort_unstable();
        slots.dedup();
        self.reclassify_slots(renderer, &slots);
    }
}
