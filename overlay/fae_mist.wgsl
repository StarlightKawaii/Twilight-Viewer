// Twilight's local arrival effect. Procedural mist and sparse fae motes;
// no image downloads, grid lines, metadata or viewer-to-viewer protocol.
fn twilight_mist(p: vec3<f32>, t: f32) -> vec2<f32> {
    // World-space curls move visibly even while a texture stays pending.
    // No flickering noise or repeated image tiles.
    let q = p * 2.2 + vec3<f32>(sin(t * 0.62) * 0.5, cos(t * 0.47) * 0.4, -t * 0.65);
    let curl = sin(q.x * 1.4 + sin(q.z * 1.7 - t * 0.8))
             + cos(q.y * 1.8 + sin(q.x + t * 0.55));
    let wave = sin(q.z * 2.4 + curl * 1.7 + t * 0.85) * 2.8;
    let ribbon = exp(-wave * wave);
    let veil = 0.5 + 0.5 * sin(q.x + q.y * 0.8 + curl + t * 0.4);
    let fog = clamp(ribbon * 0.72 + veil * 0.28, 0.0, 1.0);
    // A soft pointed oval, drifting upward and sideways like a tiny leaf.
    let cell = p * 3.8 + vec3<f32>(sin(t * 0.7 + p.z) * 0.32, cos(t * 0.5 + p.x) * 0.25, -t * 0.75);
    let seed = rez_hash(floor(cell));
    let offset = fract(cell) - vec3<f32>(0.5);
    let leaf = vec3<f32>(offset.x + offset.z * sin(t * 0.8 + seed * 6.28) * 0.6, offset.y, offset.z);
    let mote = exp(-(leaf.x * leaf.x * 230.0 + leaf.y * leaf.y * 230.0 + leaf.z * leaf.z * 32.0)) * smoothstep(0.73, 0.97, seed);
    let pulse = 0.88 + 0.12 * sin(t * 0.8 + seed * 6.2831853);
    return vec2<f32>(fog, mote * pulse);
}

fn twilight_reveal(rec: DrawRecord, in: VsOut) -> f32 {
    let mode = rec.rez.y & 0xffu;
    if (mode == 0u) { return select(1.0, 0.0, rez_still_grey(rec)); }
    if (mode == REZ_HOLOGRAM) { return 0.0; }
    if (mode == REZ_GLINT) { return 1.0; }
    let elapsed = f32(bitcast<i32>(frame.anim_clock.x - rec.rez.x)) * 0.001;
    let progress = clamp(rez_progress(rec, elapsed), 0.0, 1.0);
    if (mode == REZ_FADE) { return smoothstep(0.0, 1.0, progress); }
    let h = rez_height(rec, in);
    let front = progress * 1.6 - 0.3;
    let shown = smoothstep(h - 0.3, h + 0.3, front);
    return select(shown, 1.0 - shown, mode == REZ_DEREZ);
}

fn twilight_mist_alpha(rec: DrawRecord, in: VsOut) -> f32 {
    if ((rec.rez.y & 0xffu) == 0u && !rez_still_grey(rec)) { return 1.0; }
    let reveal = twilight_reveal(rec, in);
    let time = f32(frame.anim_clock.x) * 0.001;
    let mist = twilight_mist(in.world_pos, time);
    let strength = clamp(frame.rez_gradient[2].w, 0.0, 1.0);
    let density = (0.08 + mist.x * 0.48 + mist.y * 0.30) * strength;
    var alpha = mix(density, 1.0, reveal);
    if ((rec.rez.y & 0xffu) == REZ_DEREZ) {
        let elapsed = f32(bitcast<i32>(frame.anim_clock.x - rec.rez.x)) * 0.001;
        alpha = alpha * (1.0 - smoothstep(0.45, 1.0, rez_progress(rec, elapsed)));
    }
    return clamp(alpha, 0.0, 1.0);
}

fn twilight_mist_color(rec: DrawRecord, in: VsOut, col: vec3<f32>) -> vec3<f32> {
    if ((rec.rez.y & 0xffu) == 0u && !rez_still_grey(rec)) { return col; }
    let time = f32(frame.anim_clock.x) * 0.001;
    let mist = twilight_mist(in.world_pos, time);
    let strength = clamp(frame.rez_gradient[2].w, 0.0, 1.0);
    let moonlight = mix(frame.rez_gradient[0].rgb, frame.rez_gradient[2].rgb, mist.x);
    let colour = moonlight * (0.65 + mist.x * 0.5) + frame.rez_gradient[1].rgb * mist.y * 1.4;
    if ((rec.rez.y & 0xffu) == REZ_GLINT) {
        let elapsed = f32(bitcast<i32>(frame.anim_clock.x - rec.rez.x)) * 0.001;
        return col + colour * strength * 0.08 * (1.0 - clamp(rez_progress(rec, elapsed), 0.0, 1.0));
    }
    return mix(colour, col, twilight_reveal(rec, in));
}
