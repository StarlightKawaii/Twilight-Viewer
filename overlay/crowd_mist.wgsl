
// A few texture-free bands on the posed system body. No particle emitter,
// extra render target, texture request or full-screen effect is involved.
fn twilight_crowd_colour(p: vec3<f32>) -> vec3<f32> {
    let curl = sin(p.z * 5.0 + sin(p.x * 3.0 - p.y * 4.0));
    let wisp = 0.5 + 0.5 * sin(p.z * 13.0 + curl * 2.0);
    return mix(vec3<f32>(0.38, 0.32, 0.48), vec3<f32>(0.71, 0.66, 0.82), wisp);
}
