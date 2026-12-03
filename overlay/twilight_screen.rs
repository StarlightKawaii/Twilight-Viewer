//! One native MMO workspace. Each tab runs the real existing page body.
use crate::theme::Palette;
use egui::{Id, Vec2};
const ENABLED: &str = "twilight-workspace-enabled";
const ACTIVE: &str = "twilight-workspace-active";
const REQUEST: &str = "twilight-workspace-request";
pub(crate) const TABS: [&str; 7] = [
    "Inventory",
    "Map & Places",
    "People",
    "Groups",
    "Places",
    "My Profile",
    "Outfits",
];
pub(crate) const TAB_ORDER: [usize; 4] = [0, 6, 1, 2];
pub(crate) fn enabled(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(Id::unique(ENABLED))).unwrap_or(false)
}
pub(crate) fn active(ctx: &egui::Context) -> Option<u8> {
    ctx.data(|d| d.get_temp::<Option<u8>>(Id::unique(ACTIVE))).flatten()
}
pub(crate) fn request(ctx: &egui::Context, tab: u8) {
    ctx.data_mut(|d| d.insert_temp(Id::unique(REQUEST), tab));
}
pub(crate) fn publish_profile(ctx: &egui::Context, id: uuid::Uuid) {
    ctx.data_mut(|d| d.insert_temp(Id::unique("twilight-own-profile"), id));
}
pub(crate) fn dock_profile(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(Id::unique("twilight-profile-docked"), true));
}
fn own_profile(ctx: &egui::Context, id: &str) -> bool {
    ctx.data(|d| d.get_temp::<uuid::Uuid>(Id::unique("twilight-own-profile")))
        .is_some_and(|me| {
            !me.is_nil() && (id == format!("profile-{me}") || id == format!("profile-card-{me}"))
        })
}
fn profile_docked(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(Id::unique(ENABLED)))
        .unwrap_or(false)
        && ctx
            .data(|d| d.get_temp::<bool>(Id::unique("twilight-profile-docked")))
            .unwrap_or(false)
}
pub(crate) fn profile_hidden(ctx: &egui::Context, id: &str) -> bool {
    if super::twilight_workspace_layout::profile_claimed(ctx, id) {
        return super::twilight_workspace_layout::profile_hidden(ctx, id);
    }
    profile_docked(ctx)
        && own_profile(ctx, id)
        && ctx
            .data(|d| d.get_temp::<Option<u8>>(Id::unique(ACTIVE)))
            .flatten()
            != Some(5)
}
pub(crate) fn profile_opened(ctx: &egui::Context, id: &str) {
    if super::twilight_workspace_layout::opened_profile(ctx, id) { return; }
    if profile_docked(ctx) && own_profile(ctx, id) {
        ctx.data_mut(|d| d.insert_temp(Id::unique(REQUEST), 5u8));
    }
}
pub(crate) fn detached(ctx: &egui::Context) -> bool {
    ctx.data_mut(|d| d.get_persisted::<bool>(Id::unique("twilight-inventory-detached")))
        .unwrap_or(false)
}
pub(crate) fn set_detached(ctx: &egui::Context, value: bool) {
    ctx.data_mut(|d| d.insert_persisted(Id::unique("twilight-inventory-detached"), value));
}
pub(crate) fn publish(ctx: &egui::Context, enabled: bool, active: Option<u8>) {
    super::twilight_workspace_layout::begin(ctx);
    ctx.data_mut(|d| {
        d.insert_temp(Id::unique(ENABLED), enabled);
        d.insert_temp(Id::unique(ACTIVE), active);
    });
}
pub(crate) fn take_request(ctx: &egui::Context) -> Option<u8> {
    ctx.data_mut(|d| d.remove_temp(Id::unique(REQUEST)))
}
pub(crate) fn handles(ctx: &egui::Context, id: &str) -> bool {
    !(id == "inventory" && detached(ctx))
        && (matches!(id, "inventory" | "appearance" | "worldmap" | "people" | "places")
            || super::twilight_workspace_layout::secondary(ctx, id)
            || (profile_docked(ctx) && own_profile(ctx, id) && !profile_hidden(ctx, id)))
        && ctx
            .data(|d| d.get_temp::<bool>(Id::unique(ENABLED)))
            .unwrap_or(false)
}
pub(crate) fn show<R>(
    ctx: &egui::Context,
    p: &Palette,
    open: &mut bool,
    id: &str,
    body: impl FnOnce(&mut egui::Ui) -> R,
) -> Option<R> {
    if !*open {
        return None;
    }
    if super::twilight_workspace_layout::secondary(ctx, id) {
        return super::twilight_workspace_layout::show_secondary(ctx, p, id, body);
    }
    let active = ctx
        .data(|d| d.get_temp::<Option<u8>>(Id::unique(ACTIVE)))
        .flatten()
        .unwrap_or(0)
        .min(6);
    let owns=match active {
        0=>id=="inventory", 1=>id=="worldmap" || (id=="places" && super::twilight_workspace_layout::map_both(ctx)),
        2=>id=="people", 5=>own_profile(ctx,id), 6=>id=="appearance", _=>false,
    };
    if !owns {return None;}
    let work = super::layout::work_area(ctx);
    let size = Vec2::new(1240.0, 720.0).min(work.size() * Vec2::new(0.88, 0.86));
    let mut close = false;
    let opacity = super::surface_opacity::window(ctx, "twilight-workspace", false);
    let mut frame = super::twilight_fae::surface(p);
    frame.fill = frame.fill.gamma_multiply(opacity);
    frame.shadow.color = frame.shadow.color.gamma_multiply(opacity);
    let mut body_slot = None;
    let result = egui::Window::new("Twilight workspace")
        .id(Id::unique("twilight-workspace"))
        .title_bar(false)
        .fade_in(false)
        .fade_out(false)
        .default_pos(work.center() - size * 0.5)
        .default_size(size)
        .min_size(Vec2::new(720.0, 440.0).min(size))
        .max_size(work.size() - Vec2::splat(32.0))
        .constrain_to(work)
        .frame(frame)
        .show(ctx, |outer| {
            // Never let content's measured width/height resize the workspace.
            // A separate clipped child contains long lists and large previews.
            let bounds=outer.available_rect_before_wrap();
            outer.allocate_rect(bounds,egui::Sense::hover());
            let mut content=outer.new_child(egui::UiBuilder::new().id_salt("twilight-stable-body").max_rect(bounds));
            content.set_clip_rect(bounds.intersect(outer.clip_rect()));
            let ui=&mut content;
            body_slot = Some(ui.painter().add(egui::Shape::Noop));
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Twilight")
                        .size(21.0)
                        .color(p.violet_pale),
                );
                super::twilight_art::header(ui);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    close =
                        super::twilight_fae::button(ui, p, "Close", Vec2::new(104.0, 32.0), false)
                            .clicked();
                });
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                super::twilight_workflow_controls::center_start(ui,&[124.0,124.0,164.0,124.0]);
                for index in TAB_ORDER {
                    let label = match index {
                        0 => aurora_i18n::tr!("common-inventory"),
                        1 => aurora_i18n::tr!("common-map"),
                        2 => aurora_i18n::tr!("common-people"),
                        _ => aurora_i18n::tr!("ui-appearance-outfits"),
                    };
                    let selected = active == index as u8;
                    let response = super::twilight_fae::button(
                        ui,
                        p,
                        label,
                        Vec2::new(if index == 1 { 164.0 } else { 124.0 }, 36.0),
                        selected,
                    );
                    if response.clicked() {
                        ctx.data_mut(|d| d.insert_temp(Id::unique(REQUEST), index as u8));
                    }
                }
            });
            ui.separator();
            ui.set_min_size(ui.available_size());
            let clip = ui.clip_rect().intersect(ui.available_rect_before_wrap());
            ui.set_clip_rect(clip);
            if id == "places" && super::twilight_workspace_layout::map_both(ctx) {
                let rect = super::twilight_workspace_layout::split_travel(ui);
                let mut child = ui.new_child(egui::UiBuilder::new().id_salt("twilight-map-body").max_rect(rect));
                child.set_clip_rect(rect.intersect(ui.clip_rect()));
                body(&mut child)
            } else {
                super::twilight_workspace_layout::people_body(ctx, id == "people");
                let out = body(ui);
                super::twilight_workspace_layout::people_body(ctx, false);
                out
            }
        });
    if let Some(shown) = &result {
        if let Some(slot) = body_slot {
            super::surface_opacity::fade_after(ctx, shown.response.layer_id, slot, p, opacity);
        }
        super::twilight_fae::border_with_opacity(
            ctx,
            shown.response.layer_id,
            shown.response.rect,
            opacity,
        );
    }
    if close {
        *open = false;
        // The profile's own close handler must first settle unsaved edits.
        if active != 5 {
            ctx.data_mut(|d| d.insert_temp(Id::unique(REQUEST), 255u8));
        }
    }
    result.and_then(|r| r.inner)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn twilight_preferences_my_profile_docks_only_our_profile_in_both_styles() {
        let ctx = egui::Context::default();
        let me = uuid::Uuid::from_u128(12);
        let other = uuid::Uuid::from_u128(13);
        publish_profile(&ctx, me);
        publish(&ctx, true, Some(5));
        dock_profile(&ctx);
        assert_eq!(TAB_ORDER[1], 6);
        for id in [format!("profile-{me}"), format!("profile-card-{me}")] {
            assert!(handles(&ctx, &id));
            assert!(!profile_hidden(&ctx, &id));
            publish(&ctx, true, Some(0));
            assert!(profile_hidden(&ctx, &id));
            assert!(!handles(&ctx, &id));
            profile_opened(&ctx, &id);
            assert_eq!(take_request(&ctx), Some(5));
            publish(&ctx, true, Some(5));
        }
        assert!(!handles(&ctx, &format!("profile-{other}")));
        assert!(!profile_hidden(&ctx, &format!("profile-card-{other}")));
        publish(&ctx, false, None);
        assert!(!handles(&ctx, &format!("profile-{me}")));
        assert!(!profile_hidden(&ctx, &format!("profile-{me}")));
    }
}
