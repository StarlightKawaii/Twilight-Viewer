//! Crowd decisions use measured work time, without writing temporary quality into settings.
use super::*;
impl App {
    pub(super) fn twilight_crowd_frame(&mut self, work: Option<Duration>, _held_to: f32) {
        if self.settings.twilight_auto_graphics
            && (self.autotune.tuner.is_some() || self.settings.autotune_hold.is_some())
        {
            self.autotune_stop();
        }
        let active = self.in_front()
            && self.in_world()
            && !self.world.teleporting
            && self.vr_camera.is_none()
            && self.settings.photo_held.is_none();
        if self.settings.twilight_perf_alerts && active {
            if let Some(kind) = self.world.region_alerts.twilight_pending.take() {
                self.twilight_input.fae_alert = Some((kind, Instant::now()));
            }
            let t = &self.scene.textures.stats;
            let waiting = t.fetching + t.decoding + t.pending_upload + t.failing;
            let uploads = t.uploads_staged + t.uploads_direct;
            if self.twilight_input.fae_alert.is_none()
                && self.twilight_input.texture_watch.sample(
                    Instant::now(),
                    waiting,
                    uploads,
                    active,
                )
            {
                let kind = crate::performance_alerts::Kind::Textures;
                let (title, body) = crate::performance_alerts::keys(kind);
                let title = aurora_i18n::text(title);
                let body = aurora_i18n::text(body);
                self.world.notifications.push(
                    crate::world::notifications::Kind::Info,
                    title,
                    body,
                    crate::world::notifications::Data::None,
                );
                self.twilight_input.fae_alert = Some((kind, Instant::now()));
            }
        } else {
            self.twilight_input
                .texture_watch
                .sample(Instant::now(), 0, 0, false);
            self.world.region_alerts.twilight_pending = None;
        }
        let dt = work.map_or(0.0, |w| w.as_secs_f32());
        self.twilight_input.crowd.tick(
            dt,
            work.map(|w| w.as_secs_f32() * 1000.0),
            30.0,
            self.settings.twilight_auto_graphics,
            self.settings.twilight_club_mode,
            active,
        );
    }
}
impl App {
    pub(super) fn twilight_fae_alert(&mut self, ctx: &egui::Context, p: &crate::theme::Palette) {
        if !self.settings.twilight_perf_alerts || !self.in_world() {
            self.twilight_input.fae_alert = None;
            return;
        }
        let Some((kind, since)) = self.twilight_input.fae_alert else {
            return;
        };
        let elapsed = since.elapsed().as_secs_f32();
        if elapsed > 10.0 {
            self.twilight_input.fae_alert = None;
            return;
        }
        let (title, body) = crate::performance_alerts::keys(kind);
        let title = aurora_i18n::text(title);
        let body = aurora_i18n::text(body);
        let pulse = if self.settings.reduce_motion {
            0.75
        } else {
            0.7 + 0.15 * (elapsed * 2.2).sin()
        };
        let fade = ((10.0 - elapsed) / 1.0).clamp(0.0, 1.0);
        let work = ui::layout::work_area(ctx);
        let width = 360.0_f32.min(work.width() - 16.0).max(120.0);
        let mut dismiss = false;
        egui::Area::new(egui::Id::unique("twilight-fae-alert"))
            .fixed_pos(egui::pos2(work.center().x - width * 0.5, work.top() + 12.0))
            .movable(false)
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.multiply_opacity(fade);
                let mut frame = ui::twilight_fae::surface(p);
                frame.shadow = egui::Shadow::NONE;
                frame.stroke = egui::Stroke::NONE;
                let glow = ui.painter().add(egui::Shape::Noop);
                frame.inner_margin = egui::Margin::same(14);
                let response = frame.show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("\u{2726}").size(24.0).color(p.amber));
                        ui.label(
                            egui::RichText::new(title)
                                .size(16.0)
                                .strong()
                                .color(p.violet_pale),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            dismiss = ui
                                .small_button("\u{00d7}")
                                .on_hover_text(aurora_i18n::tr!("common-close"))
                                .clicked();
                        });
                    });
                    ui.add_space(4.0);
                    ui.label(body);
                });
                ui.painter().set(
                    glow,
                    ui::ui_raster::glow_shape(ctx, p, response.response.rect, pulse),
                );
            });
        if dismiss {
            self.twilight_input.fae_alert = None;
        }
        if !self.settings.reduce_motion {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
    }
}
