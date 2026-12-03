//! Session-only docking state. Native profile/group bodies keep their actions.
use crate::theme::Palette;
use egui::{Id, Rect};
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Detail { Person(Uuid), Group(Uuid) }
const TARGET: &str = "twilight-detail-target";
const SLOT: &str = "twilight-detail-rect";
const MAP_BODY: &str = "twilight-map-rect";
const MAP_SLOT: &str = "twilight-places-rect";
const INVENTORY_SLOT: &str = "twilight-inventory-appearance-rect";
const BODY: &str = "twilight-people-body";

pub(crate) fn normalized(tab: u8) -> Option<u8> {
    match tab { 0 | 1 | 2 | 6 => Some(tab), 3 | 5 => Some(2), 4 => Some(1), _ => None }
}
pub(crate) fn active(ctx: &egui::Context) -> Option<u8> { super::twilight_screen::active(ctx) }
pub(crate) fn enabled(ctx: &egui::Context) -> bool { super::twilight_screen::enabled(ctx) }
pub(crate) fn begin(ctx: &egui::Context) {
    ctx.data_mut(|d| { d.remove::<Rect>(Id::unique("twilight-item-preview-rect")); d.remove::<Rect>(Id::unique(INVENTORY_SLOT)); d.remove::<Rect>(Id::unique(SLOT)); d.remove::<Rect>(Id::unique(MAP_SLOT)); d.remove::<Rect>(Id::unique(MAP_BODY)); });
}
pub(crate) fn people_body(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(Id::unique(BODY), on));
}
pub(crate) fn people(ctx: &egui::Context) -> bool {
    enabled(ctx) && active(ctx) == Some(2)
        && ctx.data(|d| d.get_temp::<bool>(Id::unique(BODY))).unwrap_or(false)
}
pub(crate) fn target(ctx: &egui::Context) -> Option<Detail> {
    ctx.data(|d| d.get_temp::<Detail>(Id::unique(TARGET)))
}
pub(crate) fn select(ctx: &egui::Context, value: Detail, serial: u64) -> bool {
    let changed = ctx.data(|d| d.get_temp::<(Detail, u64)>(Id::unique("twilight-detail-selection"))) != Some((value, serial));
    ctx.data_mut(|d| {
        d.insert_temp(Id::unique(TARGET), value);
        d.insert_temp(Id::unique("twilight-detail-selection"), (value, serial));
        if let Detail::Person(id) = value {
            let mut docked = d.get_temp::<HashSet<Uuid>>(Id::unique("twilight-docked-people")).unwrap_or_default();
            docked.insert(id); d.insert_temp(Id::unique("twilight-docked-people"), docked);
        } else if let Detail::Group(id) = value {
            let mut docked = d.get_temp::<HashSet<Uuid>>(Id::unique("twilight-docked-groups")).unwrap_or_default();
            docked.insert(id); d.insert_temp(Id::unique("twilight-docked-groups"), docked);
        }
    });
    changed
}
pub(crate) fn profile_id(id: &str) -> Option<Uuid> {
    id.strip_prefix("profile-card-").or_else(|| id.strip_prefix("profile-")).and_then(|s| Uuid::parse_str(s).ok())
}
pub(crate) fn profile_claimed(ctx: &egui::Context, id: &str) -> bool {
    profile_id(id).is_some_and(|id| ctx.data(|d| d.get_temp::<HashSet<Uuid>>(Id::unique("twilight-docked-people"))).is_some_and(|set| set.contains(&id)))
}
pub(crate) fn profile_hidden(ctx: &egui::Context, id: &str) -> bool {
    enabled(ctx) && profile_claimed(ctx, id)
        && (active(ctx) != Some(2) || profile_id(id).map(Detail::Person) != target(ctx))
}
pub(crate) fn opened_profile(ctx: &egui::Context, id: &str) -> bool {
    if !enabled(ctx) { return false; }
    if !profile_claimed(ctx, id) { return false; }
    let Some(id) = profile_id(id) else { return false; };
    if target(ctx) != Some(Detail::Person(id)) { select(ctx, Detail::Person(id), 0); }
    if active(ctx) != Some(2) { super::twilight_screen::request(ctx, 2); }
    true
}
pub(crate) fn opened_group(ctx: &egui::Context, id: Uuid) {
    if enabled(ctx) {
        if target(ctx) != Some(Detail::Group(id)) { select(ctx, Detail::Group(id), 0); }
        let groups = ctx.data(|d| d.get_temp::<bool>(Id::unique("twilight-people-groups"))).unwrap_or(false);
        if active(ctx) != Some(2) || !groups { super::twilight_screen::request(ctx, 3); }
    }
}
pub(crate) fn group_hidden(ctx: &egui::Context, id: Uuid) -> bool {
    enabled(ctx) && ctx.data(|d| d.get_temp::<HashSet<Uuid>>(Id::unique("twilight-docked-groups"))).is_some_and(|set| set.contains(&id))
        && (active(ctx) != Some(2) || target(ctx) != Some(Detail::Group(id)))
}
pub(crate) fn publish_group(ctx: &egui::Context, id: Uuid) {
    ctx.data_mut(|d| d.insert_temp(Id::unique("twilight-shown-group"), id));
}
pub(crate) fn set_group_mode(ctx: &egui::Context, groups: bool) {
    let old = ctx.data(|d| d.get_temp::<bool>(Id::unique("twilight-people-groups")));
    if old != Some(groups) {
        let wrong_kind = matches!(target(ctx), Some(Detail::Group(_))) != groups;
        ctx.data_mut(|d| {
            d.insert_temp(Id::unique("twilight-people-groups"), groups);
            if wrong_kind { d.remove::<Detail>(Id::unique(TARGET)); }
        });
    }
}
pub(crate) fn split_people(ui: &mut egui::Ui) -> (Option<Rect>, Option<Rect>) {
    let rect = ui.available_rect_before_wrap();
    let left = (rect.width() * 0.32).clamp(240.0, 380.0).min(rect.width() * 0.48);
    let (list, detail) = rect.split_left_right_at_x(rect.left() + left);
    let detail = detail.shrink2(egui::vec2(8.0, 0.0));
    ui.allocate_rect(rect, egui::Sense::hover());
    ui.ctx().data_mut(|d| d.insert_temp(Id::unique(SLOT), detail));
    if target(ui.ctx()).is_none() {
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(detail).id_salt("twilight-empty-detail"));
        child.label(aurora_i18n::tr!("twilight-workspace-select-person-group"));
    }
    (Some(list), Some(detail))
}
pub(crate) fn map_panels(ctx: &egui::Context, both: bool) {
    ctx.data_mut(|d| d.insert_temp(Id::unique("twilight-map-and-places"), both));
}
pub(crate) fn map_both(ctx: &egui::Context) -> bool {
    active(ctx) == Some(1) && ctx.data(|d| d.get_temp::<bool>(Id::unique("twilight-map-and-places"))).unwrap_or(false)
}
pub(crate) fn split_travel(ui: &mut egui::Ui) -> Rect {
    let rect = ui.available_rect_before_wrap();
    let side = (rect.width() * 0.40).clamp(300.0, 470.0).min(rect.width() * 0.48);
    let (map, places) = rect.split_left_right_at_x(rect.right() - side);
    ui.ctx().data_mut(|d| d.insert_temp(Id::unique(MAP_SLOT), places.shrink2(egui::vec2(8.0, 0.0))));
    ui.ctx().data_mut(|d|d.insert_temp(Id::unique(MAP_BODY),map.shrink2(egui::vec2(4.0, 0.0))));
    places.shrink2(egui::vec2(8.0, 0.0))
}
pub(crate) fn secondary(ctx: &egui::Context, id: &str) -> bool {
    (id == "appearance" && inventory_appearance(ctx))
        || (id == "worldmap" && map_both(ctx))
        || (active(ctx) == Some(2) && profile_id(id).map(Detail::Person).is_some_and(|v| Some(v) == target(ctx)))
        || (active(ctx) == Some(2) && id == "group_profile" && matches!(target(ctx), Some(Detail::Group(g)) if ctx.data(|d| d.get_temp::<Uuid>(Id::unique("twilight-shown-group"))) == Some(g)))
}
pub(crate) fn show_secondary<R>(ctx: &egui::Context, _p: &Palette, id: &str, body: impl FnOnce(&mut egui::Ui) -> R) -> Option<R> {
    let slot = if id == "appearance" { INVENTORY_SLOT } else if id == "worldmap" { MAP_BODY } else { SLOT };
    let rect = ctx.data(|d| d.get_temp::<Rect>(Id::unique(slot)))?;
    if rect.width() < 1.0 || rect.height() < 1.0 { return None; }
    Some(egui::Area::new(Id::unique(("twilight-detail-pane", id)))
        .order(egui::Order::Middle).fixed_pos(rect.min).movable(false).constrain(false)
        .show(ctx, |ui| {
            ui.set_min_size(rect.size()); ui.set_max_size(rect.size()); ui.set_clip_rect(rect);
            body(ui)
        }).inner)
}

/// Inventory keeps its real avatar editor beside the item tree by default.
pub(crate) fn inventory_preview(ctx:&egui::Context)->bool {
    ctx.data_mut(|d|d.get_persisted::<bool>(Id::unique("twilight-inventory-preview-tab"))).unwrap_or(false)
}
pub(crate) fn inventory_tabs(ui:&mut egui::Ui,_p:&Palette)->bool {
    let mut preview=inventory_preview(ui.ctx());
    ui.horizontal(|ui| {
        super::twilight_workflow_controls::center_start(ui,&[112.0,112.0]);
        if ui.add_sized([112.0,28.0],egui::Button::selectable(!preview,aurora_i18n::tr!("common-appearance"))).clicked(){preview=false;}
        if ui.add_sized([112.0,28.0],egui::Button::selectable(preview,aurora_i18n::tr!("twilight-workflow-preview"))).clicked(){preview=true;}
    });
    ui.ctx().data_mut(|d|d.insert_persisted(Id::unique("twilight-inventory-preview-tab"),preview));
    ui.separator();
    preview
}
pub(crate) fn inventory_slot(ui:&mut egui::Ui) {
    let rect=ui.available_rect_before_wrap();
    ui.allocate_rect(rect,egui::Sense::hover());
    ui.ctx().data_mut(|d|d.insert_temp(Id::unique(INVENTORY_SLOT),rect));
}
pub(crate) fn inventory_appearance(ctx:&egui::Context)->bool {
    enabled(ctx) && active(ctx)==Some(0) && !super::twilight_screen::detached(ctx) && !inventory_preview(ctx)
        && ctx.data(|d|d.get_temp::<Rect>(Id::unique(INVENTORY_SLOT))).is_some()
}
/// Inventory always keeps the avatar pane, even after opening the outfit list.
/// The main Outfits tab always runs the native outfits UI.
pub(crate) fn appearance_preview(ctx:&egui::Context,list_mode:bool)->bool {
    inventory_appearance(ctx) || (!(enabled(ctx) && active(ctx)==Some(6)) && !list_mode)
}

/// Only native viewers explicitly opened through Inventory are docked. Drafts
/// remain owned by their native editor when another item/tab is selected.
pub(crate) fn preview_item(ctx:&egui::Context,item:Uuid) {
    ctx.data_mut(|d| {
        d.insert_persisted(Id::unique("twilight-inventory-preview-tab"),true);
        d.insert_temp(Id::unique("twilight-item-preview-target"),item);
        let mut set=d.get_temp::<HashSet<Uuid>>(Id::unique("twilight-docked-items")).unwrap_or_default();
        set.insert(item);d.insert_temp(Id::unique("twilight-docked-items"),set);
    });
}
pub(crate) fn item_slot(ui:&mut egui::Ui,item:Option<Uuid>) {
    let rect=ui.available_rect_before_wrap();
    ui.ctx().data_mut(|d| {
        d.insert_temp(Id::unique("twilight-item-preview-rect"),rect);
        d.insert_temp(Id::unique("twilight-item-preview-target"),item.unwrap_or(Uuid::nil()));
    });
    ui.allocate_rect(rect,egui::Sense::hover());
}
pub(crate) fn native_item(id:&str)->Option<Uuid> {
    if let Some(rest)=id.strip_prefix("gesture_"){return Uuid::parse_str(rest).ok();}
    for prefix in ["notecard_preview_","inventory_preview_","script_editor_"] {
        if let Some(rest)=id.strip_prefix(prefix) {
            let (owner,item)=rest.split_once('_')?;
            let owner=Uuid::parse_str(owner).ok()?;
            if prefix=="script_editor_" && !owner.is_nil(){return None;}
            return Uuid::parse_str(item).ok();
        }
    }
    None
}
/// None is a normal floater; Some(false) is an inactive retained editor.
pub(crate) fn item_dock(ctx:&egui::Context,id:&str)->Option<bool> {
    if !enabled(ctx){return None;}
    let item=native_item(id)?;
    let claimed=ctx.data(|d|d.get_temp::<HashSet<Uuid>>(Id::unique("twilight-docked-items"))).is_some_and(|set|set.contains(&item));
    if !claimed{return None;}
    Some(active(ctx)==Some(0) && inventory_preview(ctx) && !super::twilight_screen::detached(ctx)
        && ctx.data(|d|d.get_temp::<Uuid>(Id::unique("twilight-item-preview-target")))==Some(item)
        && ctx.data(|d|d.get_temp::<Rect>(Id::unique("twilight-item-preview-rect"))).is_some())
}
pub(crate) fn show_item<R>(ctx:&egui::Context,id:&str,body:impl FnOnce(&mut egui::Ui)->R)->Option<R> {
    let rect=ctx.data(|d|d.get_temp::<Rect>(Id::unique("twilight-item-preview-rect")))?;
    Some(egui::Area::new(Id::unique(id)).order(egui::Order::Middle).fixed_pos(rect.min).movable(false).constrain(false)
        .show(ctx,|ui| {
            let mut inner=ui.new_child(egui::UiBuilder::new().id_salt("item-body").max_rect(rect));
            inner.set_clip_rect(rect);ui.allocate_rect(rect,egui::Sense::hover());body(&mut inner)
        }).inner)
}
