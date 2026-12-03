//! Small desktop camera adjustments. Never changes avatar or animation state.
use glam::Vec3;

pub(crate) const LIMIT_CM: f32 = 30.0;

pub(crate) fn sanitize_cm(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(-LIMIT_CM, LIMIT_CM)
    } else {
        0.0
    }
}

pub(crate) fn adjust(
    eye: Vec3,
    forward: Vec3,
    forward_cm: f32,
    height_cm: f32,
    allowed: bool,
) -> Vec3 {
    if !allowed {
        return eye;
    }
    // Flatten the heading: looking down must not turn "forward" into "down".
    let horizontal = Vec3::new(forward.x, forward.y, 0.0);
    let horizontal = if horizontal.is_finite() {
        horizontal.normalize_or(Vec3::X)
    } else {
        Vec3::X
    };
    eye + horizontal * (sanitize_cm(forward_cm) * 0.01) + Vec3::Z * (sanitize_cm(height_cm) * 0.01)
}
