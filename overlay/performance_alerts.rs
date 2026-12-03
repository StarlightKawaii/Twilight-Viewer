//! Evidence-based local alerts. No names, asset IDs or script inspection.
use std::time::{Duration, Instant};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Scripts,
    Server,
    Textures,
}
#[derive(Default, Debug)]
pub(crate) struct RegionWatch {
    region: Option<u64>,
    last_sample: Option<Instant>,
    bad_since: Option<Instant>,
    last_alert: Option<Instant>,
}
impl RegionWatch {
    pub(crate) fn sample(
        &mut self,
        region: u64,
        now: Instant,
        fps: Option<f32>,
        dilation: Option<f32>,
        frame: Option<f32>,
        script: Option<f32>,
    ) -> Option<Kind> {
        if self.region != Some(region) {
            *self = Self {
                region: Some(region),
                ..Self::default()
            };
        }
        let stale = self
            .last_sample
            .replace(now)
            .is_some_and(|last| now.saturating_duration_since(last) > Duration::from_secs(10));
        if stale {
            self.bad_since = None;
        }
        let finite = |x: Option<f32>| x.filter(|v| v.is_finite() && *v >= 0.0);
        let slow =
            finite(fps).is_some_and(|v| v < 35.0) || finite(dilation).is_some_and(|v| v < 0.85);
        if !slow {
            self.bad_since = None;
            return None;
        }
        let since = *self.bad_since.get_or_insert(now);
        if now.saturating_duration_since(since) < Duration::from_secs(15)
            || self
                .last_alert
                .is_some_and(|last| now.saturating_duration_since(last) < Duration::from_secs(300))
        {
            return None;
        }
        self.last_alert = Some(now);
        // Script time alone is never called lag; a slow region and a large
        // script share must agree. Individual culprits are never inferred.
        Some(
            if finite(script)
                .zip(finite(frame))
                .is_some_and(|(s, f)| s >= 10.0 && f > 0.0 && s / f >= 0.5)
            {
                Kind::Scripts
            } else {
                Kind::Server
            },
        )
    }
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }
}
#[derive(Default)]
pub(crate) struct TextureWatch {
    uploads: u64,
    last_progress: Option<Instant>,
    last_alert: Option<Instant>,
}
impl TextureWatch {
    pub(crate) fn sample(
        &mut self,
        now: Instant,
        waiting: usize,
        uploads: u64,
        active: bool,
    ) -> bool {
        if !active || waiting < 8 || uploads != self.uploads {
            self.uploads = uploads;
            self.last_progress = Some(now);
            return false;
        }
        let progress = *self.last_progress.get_or_insert(now);
        if now.saturating_duration_since(progress) < Duration::from_secs(20)
            || self
                .last_alert
                .is_some_and(|last| now.saturating_duration_since(last) < Duration::from_secs(300))
        {
            return false;
        }
        self.last_alert = Some(now);
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn script_time_alone_does_not_blame_scripts_or_low_viewer_fps() {
        let start = Instant::now();
        let mut r = RegionWatch::default();
        for s in 0..30 {
            assert_eq!(
                r.sample(
                    1,
                    start + Duration::from_secs(s),
                    Some(45.0),
                    Some(1.0),
                    Some(22.0),
                    Some(19.0)
                ),
                None
            );
        }
        let mut alert = None;
        for s in 30..47 {
            alert = alert.or(r.sample(
                1,
                start + Duration::from_secs(s),
                Some(25.0),
                Some(0.7),
                Some(40.0),
                Some(25.0),
            ));
        }
        assert_eq!(alert, Some(Kind::Scripts));
        assert_eq!(
            r.sample(
                1,
                start + Duration::from_secs(48),
                Some(20.0),
                Some(0.6),
                Some(40.0),
                Some(25.0)
            ),
            None
        );
        assert_eq!(
            r.sample(
                2,
                start + Duration::from_secs(50),
                Some(20.0),
                Some(0.6),
                Some(40.0),
                Some(25.0)
            ),
            None
        );
    }
    #[test]
    fn stale_statistics_and_texture_progress_reset_the_wait() {
        let now = Instant::now();
        let mut r = RegionWatch::default();
        assert_eq!(r.sample(1, now, Some(20.0), None, None, None), None);
        assert_eq!(
            r.sample(
                1,
                now + Duration::from_secs(30),
                Some(20.0),
                None,
                None,
                None
            ),
            None
        );
        let mut t = TextureWatch::default();
        assert!(!t.sample(now, 10, 1, true));
        assert!(!t.sample(now + Duration::from_secs(19), 10, 1, true));
        assert!(!t.sample(now + Duration::from_secs(20), 10, 2, true));
        assert!(t.sample(now + Duration::from_secs(41), 10, 2, true));
        assert!(!t.sample(now + Duration::from_secs(45), 10, 2, true));
    }
}

pub(crate) fn keys(kind: Kind) -> (&'static str, &'static str) {
    match kind {
        Kind::Scripts => ("twilight-alert-script-title", "twilight-alert-script-body"),
        Kind::Server => ("twilight-alert-server-title", "twilight-alert-server-body"),
        Kind::Textures => (
            "twilight-alert-texture-title",
            "twilight-alert-texture-body",
        ),
    }
}
