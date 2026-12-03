//! Local evidence only. Sending remains the native report form's user action.
use super::*;
pub(super) use crate::safety_evidence::Evidence as SafetyRecord;
use crate::world::inventory::asset_ids::AssetIds;
impl App {
    pub(super) fn twilight_safety_observe(&mut self) {
        let rev = crate::asset_safety::revision();
        if rev == self.twilight_input.safety_revision {
            return;
        }
        self.twilight_input.safety_revision = rev;
        for flag in crate::asset_safety::flags() {
            if self
                .twilight_safety_records
                .iter()
                .any(|r| r.id == flag.id && r.kind == flag.kind)
            {
                continue;
            }
            let asset = uuid::Uuid::from_u128(flag.id);
            let mut objects = Vec::new();
            for (i, o) in self.world.objects.iter() {
                let used = match flag.kind {
                    crate::asset_safety::Kind::Mesh => o
                        .visual_volume()
                        .sculpt
                        .is_some_and(|s| o.visual_volume().is_mesh() && s.texture == asset),
                    crate::asset_safety::Kind::Texture => self.scene.gpu.get(i).is_some_and(|g| {
                        g.faces
                            .iter()
                            .any(|f| f.tex_id == asset || f.aux_tex.contains(&asset))
                    }),
                };
                if used {
                    objects.push(o.full_id);
                    if objects.len() >= 16 {
                        break;
                    }
                }
            }
            if self.twilight_safety_records.len() >= 100 {
                self.twilight_safety_records.remove(0);
            }
            self.twilight_safety_records.push(SafetyRecord::new(
                flag,
                objects,
                self.world.region_name(),
                self.world.agent.position.to_array(),
            ));
        }
        let kind = crate::performance_alerts::Kind::Safety;
        self.twilight_input.fae_alert = Some((kind, Instant::now()));
        let (title, body) = crate::performance_alerts::keys(kind);
        self.world.notifications.push(
            crate::world::notifications::Kind::Info,
            aurora_i18n::text(title),
            aurora_i18n::text(body),
            crate::world::notifications::Data::None,
        );
    }
    pub(super) fn twilight_safety_ui(&mut self, ctx: &egui::Context) {
        if !self.twilight_input.safety_open {
            return;
        }
        let mut open = true;
        let mut report = None;
        // Unlike the throttled per-frame cache, diagnostics checks current
        // inventory rights even immediately after an item/permission change.
        let ids = AssetIds::diagnostics(&self.world);
        egui::Window::new(aurora_i18n::tr!("twilight-safety-title"))
            .open(&mut open)
            .default_width(560.0)
            .show(ctx, |ui| {
                ui.label(aurora_i18n::tr!("twilight-safety-help"));
                ui.label(aurora_i18n::tr!("twilight-safety-protected-help"));
                if self.twilight_safety_records.is_empty() {
                    ui.label(aurora_i18n::tr!("twilight-safety-empty"));
                }
                egui::ScrollArea::vertical()
                    .max_height(480.0)
                    .show(ui, |ui| {
                        for (i, r) in self.twilight_safety_records.iter().enumerate().rev() {
                            egui::CollapsingHeader::new(format!(
                                "{}: {}",
                                r.kind_label(),
                                ids.id(uuid::Uuid::from_u128(r.id))
                            ))
                            .id_salt(("twilight-safety", i, r.id))
                            .show(ui, |ui| {
                                ui.label(r.text(&ids));
                                ui.horizontal(|ui| {
                                    if ui
                                        .button(aurora_i18n::tr!("twilight-safety-copy"))
                                        .clicked()
                                    {
                                        ctx.copy_text(r.text(&AssetIds::diagnostics(&self.world)));
                                    }
                                    if ui
                                        .button(aurora_i18n::tr!("twilight-safety-report"))
                                        .clicked()
                                    {
                                        report = Some(i);
                                    }
                                });
                            });
                        }
                    });
            });
        self.twilight_input.safety_open = open;
        if let Some(i) = report {
            let r = self.twilight_safety_records[i].clone();
            let text = r.text(&AssetIds::diagnostics(&self.world));
            self.open_report_abuse(r.objects.first().copied().map_or(
                crate::report_abuse::ReportTarget::Nothing,
                crate::report_abuse::ReportTarget::Object,
            ));
            self.report_abuse.form.details = text
                .chars()
                .take(crate::report_abuse::DETAILS_MAX_CHARS)
                .collect();
        }
    }
}
