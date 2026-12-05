
#[path = "frame_limiter.rs"]
mod frame_limiter;

fn frame_limiter_card(ui: &mut egui::Ui, p: &Palette, s: &Snapshot) {
    use frame_limiter::FrameLimiter;
    let summary = match frame_limiter::classify(s.frame_ms, s.parts.cpu, s.parts.gpu, s.parts.render_thread) {
        FrameLimiter::Gpu(index, ms) => tr!(
            "twilight-limiter-gpu",
            stage = crate::ui::perf::gpu_part_names()[index].0,
            time = fmt::ms(f64::from(ms))
        ),
        FrameLimiter::Cpu(index, ms) => tr!(
            "twilight-limiter-cpu",
            stage = crate::ui::perf::cpu_part_names()[index].0,
            time = fmt::ms(f64::from(ms))
        ),
        FrameLimiter::RenderThread(ms) => tr!("twilight-limiter-render", time = fmt::ms(f64::from(ms))),
        FrameLimiter::Waiting(ms) => tr!("twilight-limiter-wait", time = fmt::ms(f64::from(ms))),
        FrameLimiter::Sampling => tr!("twilight-limiter-sampling").to_owned(),
        FrameLimiter::Unclear => tr!("twilight-limiter-unclear").to_owned(),
    };
    draw::card(ui, p, |ui| {
        draw::card_title(ui, p, tr!("twilight-limiter-title"), "");
        draw::text(ui, summary, draw::BODY, p.ink);
        if s.parts.gpu.is_none() {
            draw::text(ui, tr!("twilight-limiter-no-gpu"), draw::SMALL, p.muted);
        }
    });
}
