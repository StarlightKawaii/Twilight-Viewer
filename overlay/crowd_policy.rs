//! Pure, reversible crowd decisions. No grid, filesystem or UI access.
#[derive(Default)]
pub(crate) struct CrowdAuto {
    pub(crate) mist: bool,
    pub(crate) frozen: bool,
    relief_steps: u16,
    average_ms: f32,
    bad: f32,
    very_bad: f32,
    good: f32,
    excellent: f32,
}
impl CrowdAuto {
    pub(crate) fn lod_factor(&self) -> f32 {
        4.0
    }
    pub(crate) fn relief_steps(&self) -> u16 {
        self.relief_steps
    }
    pub(crate) fn tick(
        &mut self,
        dt: f32,
        work_ms: Option<f32>,
        target: f32,
        auto: bool,
        manual: bool,
        active: bool,
    ) {
        if !auto && !manual {
            *self = Self::default();
            return;
        }
        if !auto {
            self.relief_steps = 0;
            self.mist = false;
        }
        if !active || work_ms.is_none_or(|m| !m.is_finite() || m <= 0.0) {
            self.bad = 0.0;
            self.very_bad = 0.0;
            self.good = 0.0;
            self.excellent = 0.0;
            return;
        }
        let dt = dt.clamp(0.0, 0.5);
        let ms = work_ms.unwrap().clamp(1.0, 1000.0);
        self.average_ms = if self.average_ms == 0.0 {
            ms
        } else {
            self.average_ms + (ms - self.average_ms) * (1.0 - (-dt / 1.0).exp())
        };
        let fps = 1000.0 / self.average_ms;
        let target = target.clamp(10.0, 120.0);
        self.bad = if fps < target { self.bad + dt } else { 0.0 };
        if auto && self.bad >= 3.0 {
            self.relief_steps = self.relief_steps.saturating_add(1).min(512);
            self.mist = true;
            self.bad = 0.0;
            self.excellent = 0.0;
        }
        let mist = manual || self.mist;
        self.very_bad = if mist && fps < 18.0_f32.min(target * 0.6) {
            self.very_bad + dt
        } else {
            0.0
        };
        if self.very_bad >= 3.0 {
            self.frozen = true;
            self.good = 0.0;
        }
        self.good = if fps > 24.0_f32.min(target * 0.9) {
            self.good + dt
        } else {
            0.0
        };
        if self.good >= 5.0 {
            self.frozen = false;
        }
        self.excellent = if fps > target * 1.15 {
            self.excellent + dt
        } else {
            0.0
        };
        if self.relief_steps > 0 && self.excellent >= 10.0 {
            self.relief_steps -= 1;
            self.excellent = 0.0;
        }
        self.mist = self.relief_steps > 0;
        if !manual && !self.mist {
            self.frozen = false;
        }
    }
}
pub(crate) fn should_mist(
    enabled: bool,
    own: bool,
    friend: bool,
    keep_friends: bool,
    exception: u8,
) -> bool {
    enabled && !own && !matches!(exception, 2 | 3) && !(keep_friends && friend)
}
pub(crate) fn body_part(name: &str) -> bool {
    matches!(name, "head" | "upper" | "lower")
}
#[cfg(test)]
mod tests {
    use super::*;
    fn frames(s: &mut CrowdAuto, seconds: f32, ms: f32, auto: bool, manual: bool) {
        for _ in 0..(seconds * 10.0) as usize {
            s.tick(0.1, Some(ms), 30.0, auto, manual, true);
        }
    }
    #[test]
    fn automatic_steps_have_delay_and_recover_without_changing_user_settings() {
        let mut s = CrowdAuto::default();
        frames(&mut s, 2.0, 80.0, true, false);
        assert!(!s.mist && !s.frozen);
        frames(&mut s, 5.0, 80.0, true, false);
        assert!(s.mist && s.frozen);
        frames(&mut s, 8.0, 20.0, true, false);
        assert!(s.mist && !s.frozen);
        frames(&mut s, 45.0, 20.0, true, false);
        assert!(!s.mist && !s.frozen);
        frames(&mut s, 8.0, 80.0, false, true);
        assert!(!s.mist && s.frozen);
        s.tick(0.1, Some(80.0), 30.0, false, false, true);
        assert!(!s.mist && !s.frozen);
    }
    #[test]
    fn lod_is_maximum_until_avatars_have_been_reduced_for_a_while() {
        let mut s = CrowdAuto::default();
        frames(&mut s, 8.0, 80.0, true, false);
        assert!(s.mist && s.frozen);
        assert_eq!(s.lod_factor(), 4.0);
        frames(&mut s, 10.0, 80.0, true, false);
        assert_eq!(s.lod_factor(), 4.0);
        assert!(s.relief_steps() >= 5);
        frames(&mut s, 20.0, 20.0, true, false);
        assert_eq!(s.lod_factor(), 4.0);
    }
    #[test]
    fn paused_or_background_frames_do_not_trigger_crowd_changes() {
        let mut s = CrowdAuto::default();
        for _ in 0..1000 {
            s.tick(0.1, Some(100.0), 30.0, true, false, false);
        }
        assert!(!s.mist && !s.frozen);
    }
    #[test]
    fn own_friends_and_explicit_full_render_choices_are_spared() {
        assert!(!should_mist(true, true, false, false, 0));
        assert!(!should_mist(true, false, true, true, 0));
        assert!(should_mist(true, false, true, false, 0));
        assert!(should_mist(true, false, false, true, 0));
        assert!(!should_mist(true, false, false, false, 2));
        assert!(!should_mist(true, false, false, false, 3));
    }
}
