// The first physical hit decides: an unmarked wall absorbs the ray and
// cannot expose a reflective wall hidden behind it. Terrain/water are dry.
fn twilight_reflection_estimate(request: &Request) -> Estimate {
    if !request.reflectors.iter().any(|r| r.reflectivity > 0.0) {
        return Estimate::of(&[None; RAYS]);
    }
    let mut energy = 0.0;
    let mut reflected = 0usize;
    let hits = std::array::from_fn(|k| {
        let dir = directions()[k];
        let mut best = request.ground[k].unwrap_or(RANGE);
        let mut reflection = 0.0;
        for r in &request.reflectors {
            if let Some(t) = nearest(&r.surface, request.from, dir * best) {
                best *= t;
                reflection = r.reflectivity;
            }
        }
        if best < RANGE && reflection > 0.0 {
            energy += reflection;
            reflected += 1;
            Some(best)
        } else { None }
    });
    let mut estimate = Estimate::of(&hits);
    estimate.enclosure *= energy / reflected.max(1) as f32;
    estimate
}

impl Scene {
    pub fn set_twilight_acoustics(&mut self, materials: &std::collections::HashMap<Uuid, u8>) {
        if &self.twilight_acoustic_materials != materials {
            self.twilight_acoustic_materials.clone_from(materials);
            self.sound_reverb.next = None;
        }
    }
}
