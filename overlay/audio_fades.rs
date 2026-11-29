//! Ambient gain transitions use audio time, independently of render FPS.
pub(super) fn target(current: f32, wanted: f32, frames: usize, ambient: bool, stopping: bool) -> f32 {
    if !ambient { return wanted; }
    let wanted = if wanted.is_finite() { wanted.clamp(0.0, 1.0) } else { 0.0 };
    if (wanted - current).abs() < 0.0001 { return wanted; }
    let seconds = if stopping { 0.06 } else { 0.10 };
    current + (wanted - current) * (1.0 - (-(frames as f32) / (48_000.0 * seconds)).exp())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transitions_follow_audio_time_across_callback_sizes() {
        let render = |frames, count| {
            let mut value = 0.0;
            for _ in 0..count { value = target(value, 1.0, frames, true, false); }
            value
        };
        let a = render(480, 10);
        let b = render(240, 20);
        assert!((a - b).abs() < 0.00001);
        assert!(a > 0.60 && a < 0.65);
        assert_eq!(target(0.0, 1.0, 240, false, false), 1.0);
    }
    #[test]
    fn stop_has_a_finite_quiet_tail_without_overshoot() {
        let mut v = 1.0;
        for _ in 0..100 {
            let next = target(v, 0.0, 480, true, true);
            assert!(next <= v && next >= 0.0);
            v = next;
        }
        assert_eq!(v, 0.0);
    }
}
