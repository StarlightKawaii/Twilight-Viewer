//! Uses the monitor's smoothed frame timings. CPU and GPU work can overlap,
//! so compare the measured lanes instead of adding their times together.

#[derive(Debug, PartialEq)]
pub enum FrameLimiter {
    Sampling,
    Gpu(usize, f32),
    Cpu(usize, f32),
    RenderThread(f32),
    Waiting(f32),
    Unclear,
}

pub fn classify<const N: usize>(
    frame_ms: f32,
    cpu: [f32; 7],
    gpu: Option<[f32; N]>,
    render_thread: Option<f32>,
) -> FrameLimiter {
    fn valid(ms: f32) -> bool {
        ms.is_finite() && ms >= 0.0
    }

    fn longest(parts: &[f32]) -> Option<(usize, f32)> {
        parts.iter().copied().enumerate().max_by(|a, b| a.1.total_cmp(&b.1))
    }

    if !valid(frame_ms) || frame_ms == 0.0 || !cpu.into_iter().all(valid) {
        return FrameLimiter::Sampling;
    }

    let cpu_busy: f32 = cpu[..6].iter().sum();
    let render = render_thread.filter(|&ms| valid(ms)).unwrap_or(0.0);
    let gpu = gpu.filter(|parts| parts.iter().copied().all(valid));
    let gpu_busy: f32 = gpu.as_ref().map_or(0.0, |parts| parts.iter().sum());
    let work_threshold = frame_ms * 0.65;

    if gpu_busy >= work_threshold && gpu_busy > cpu_busy.max(render) * 1.15 {
        if let Some((index, ms)) = gpu.as_ref().and_then(|parts| longest(parts)) {
            return FrameLimiter::Gpu(index, ms);
        }
    }
    if render >= work_threshold && render > cpu_busy.max(gpu_busy) * 1.15 {
        return FrameLimiter::RenderThread(render);
    }
    if cpu_busy >= work_threshold && cpu_busy > render.max(gpu_busy) * 1.15 {
        if let Some((index, ms)) = longest(&cpu[..6]) {
            return FrameLimiter::Cpu(index, ms);
        }
    }
    if cpu[6] >= frame_ms * 0.5 && gpu_busy.max(render).max(cpu_busy) < work_threshold {
        return FrameLimiter::Waiting(cpu[6]);
    }
    FrameLimiter::Unclear
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_work_can_explain_cpu_waiting() {
        assert_eq!(
            classify(32.0, [2.0, 2.0, 1.0, 1.0, 1.0, 1.0, 24.0], Some([5.0, 21.0]), None),
            FrameLimiter::Gpu(1, 21.0)
        );
    }

    #[test]
    fn names_the_largest_cpu_stage_without_gpu_timings() {
        assert_eq!(
            classify::<2>(32.0, [2.0, 16.0, 3.0, 2.0, 1.0, 1.0, 7.0], None, None),
            FrameLimiter::Cpu(1, 16.0)
        );
    }

    #[test]
    fn handles_render_thread_and_pacing() {
        let cpu = [1.0, 2.0, 1.0, 1.0, 1.0, 1.0, 25.0];
        assert_eq!(classify::<2>(32.0, cpu, None, Some(25.0)), FrameLimiter::RenderThread(25.0));
        assert_eq!(classify(32.0, cpu, Some([2.0, 2.0]), None), FrameLimiter::Waiting(25.0));
    }

    #[test]
    fn ambiguous_and_missing_data_are_not_false_attributions() {
        assert_eq!(classify(32.0, [4.0; 7], Some([10.0, 14.0]), None), FrameLimiter::Unclear);
        assert_eq!(classify::<2>(0.0, [0.0; 7], None, None), FrameLimiter::Sampling);
    }
}
