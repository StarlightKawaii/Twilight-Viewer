//! Smooth animated local eye translation; world motion and mouse aim stay live.
#[derive(Default)]
pub(crate) struct EyeSmoother {
    last: Option<[f32; 3]>,
    seated: bool,
}

impl EyeSmoother {
    pub(crate) fn reset(&mut self) {
        self.last = None;
    }

    pub(crate) fn update(
        &mut self,
        target: Option<[f32; 3]>,
        dt: f32,
        seated: bool,
    ) -> Option<[f32; 3]> {
        let Some(target) = target.filter(|p| p.iter().all(|v| v.is_finite())) else {
            self.reset();
            return None;
        };
        let previous = self.last;
        let distance2 = previous.map_or(f32::INFINITY, |old| {
            (0..3).map(|i| (target[i] - old[i]).powi(2)).sum::<f32>()
        });
        // A new view, seat, large pose change or stall starts at the real eye.
        let snap = previous.is_none()
            || self.seated != seated
            || distance2 > 0.25
            || !dt.is_finite()
            || dt > 0.25;
        let next = if snap {
            target
        } else {
            let old = previous.unwrap_or(target);
            let k = 1.0 - 2.0_f32.powf(-dt.max(0.0) / 0.045);
            if distance2 < 0.000_000_04 {
                old
            } else {
                std::array::from_fn(|i| old[i] + (target[i] - old[i]) * k)
            }
        };
        self.last = Some(next);
        self.seated = seated;
        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn noisy_head_translation_is_filtered_without_a_delayed_first_frame() {
        let mut filter = EyeSmoother::default();
        assert_eq!(
            filter.update(Some([0.1, 0.0, 0.7]), 0.016, false),
            Some([0.1, 0.0, 0.7])
        );
        let point = filter.update(Some([0.1, 0.0, 0.72]), 0.016, false).unwrap();
        assert!(point[2] > 0.7 && point[2] < 0.71);
    }
    #[test]
    fn settling_is_independent_of_frame_rate() {
        let run = |frames: u32| {
            let mut f = EyeSmoother::default();
            f.update(Some([0.0; 3]), 0.0, false);
            for _ in 0..frames {
                f.update(Some([0.1; 3]), 0.1 / frames as f32, false);
            }
            f.last.unwrap()
        };
        for (a, b) in run(3).iter().zip(run(12)) {
            assert!((*a - b).abs() < 0.00001);
        }
    }
    #[test]
    fn view_seat_large_pose_and_stall_changes_do_not_drag_the_camera() {
        let mut f = EyeSmoother::default();
        f.update(Some([0.0; 3]), 0.016, false);
        assert_eq!(f.update(Some([0.1; 3]), 0.016, true), Some([0.1; 3]));
        assert_eq!(f.update(Some([1.0; 3]), 0.016, true), Some([1.0; 3]));
        assert_eq!(f.update(Some([1.1; 3]), 0.4, true), Some([1.1; 3]));
        f.reset();
        assert_eq!(f.update(Some([1.2; 3]), 0.016, true), Some([1.2; 3]));
    }
    #[test]
    fn invalid_samples_clear_history_and_submillimetre_noise_stays_still() {
        let mut f = EyeSmoother::default();
        f.update(Some([0.0; 3]), 0.016, false);
        assert_eq!(f.update(Some([0.00001; 3]), 0.016, false), Some([0.0; 3]));
        assert_eq!(f.update(Some([f32::NAN; 3]), 0.016, false), None);
        assert_eq!(f.update(Some([0.1; 3]), 0.016, false), Some([0.1; 3]));
    }
}
