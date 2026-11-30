//! One native MMO workspace. Each tab runs the real existing page body.
use egui::{Vec2,Id};
use crate::theme::Palette;
const ENABLED: &str="twilight-workspace-enabled";
const ACTIVE: &str="twilight-workspace-active";
const REQUEST: &str="twilight-workspace-request";
pub(crate) const TABS: [&str;5]=["Inventory & Appearance","Map","People","Groups","Places"];
pub(crate) fn detached(ctx:&egui::Context)->bool {ctx.data_mut(|d|d.get_persisted::<bool>(Id::unique("twilight-inventory-detached"))).unwrap_or(false)}
pub(crate) fn set_detached(ctx:&egui::Context,value:bool) {ctx.data_mut(|d|d.insert_persisted(Id::unique("twilight-inventory-detached"),value));}
pub(crate) fn publish(ctx:&egui::Context,enabled:bool,active:Option<u8>) {
    ctx.data_mut(|d| {d.insert_temp(Id::unique(ENABLED),enabled);d.insert_temp(Id::unique(ACTIVE),active);});
}
pub(crate) fn take_request(ctx:&egui::Context)->Option<u8> {ctx.data_mut(|d|d.remove_temp(Id::unique(REQUEST)))}
pub(crate) fn handles(ctx:&egui::Context,id:&str)->bool {
    !(id=="inventory" && detached(ctx)) && matches!(id,"inventory"|"worldmap"|"people"|"places") && ctx.data(|d|d.get_temp::<bool>(Id::unique(ENABLED))).unwrap_or(false)
}
pub(crate) fn show<R>(ctx:&egui::Context,p:&Palette,open:&mut bool,body:impl FnOnce(&mut egui::Ui)->R)->Option<R> {
    if !*open {return None;}
    let active=ctx.data(|d|d.get_temp::<Option<u8>>(Id::unique(ACTIVE))).flatten().unwrap_or(0).min(4);
    let work=super::layout::work_area(ctx);
    let size=Vec2::new(1240.0,720.0).min(work.size()-Vec2::splat(16.0));
    let mut close=false;
    let result=egui::Window::new("Twilight workspace").id(Id::unique("twilight-workspace"))
        .title_bar(false).fade_in(false).fade_out(false).default_pos(work.center()-size*0.5)
        .default_size(size).min_size(Vec2::new(540.0,420.0).min(size)).max_size(work.size())
        .constrain_to(work).frame(egui::Frame::new().fill(p.panel).stroke(egui::Stroke::new(1.0,p.violet_light)).inner_margin(12))
        .show(ctx,|ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Twilight").size(21.0).color(p.violet_pale));
                super::twilight_art::header(ui);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    close=ui.add_sized([68.0,30.0],egui::Button::new("Close")).clicked();
                });
            });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for (index,label) in TABS.iter().enumerate() {
                    let selected=active==index as u8;
                    let response=ui.add_sized([if index==0 {190.0} else {100.0},34.0],egui::Button::new(*label).selected(selected));
                    if selected {ui.painter().line_segment([response.rect.left_bottom(),response.rect.right_bottom()],egui::Stroke::new(2.0,p.amber));}
                    if response.clicked() {ctx.data_mut(|d|d.insert_temp(Id::unique(REQUEST),index as u8));}
                }
            });
            ui.separator();
            ui.set_min_size(ui.available_size());
            let clip=ui.clip_rect().intersect(ui.available_rect_before_wrap());
            ui.set_clip_rect(clip);
            body(ui)
        });
    if close {*open=false;ctx.data_mut(|d|d.insert_temp(Id::unique(REQUEST),255u8));}
    result.and_then(|r|r.inner)
}
