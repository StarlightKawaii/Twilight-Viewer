//! Exercise the actual attachment rows through real egui pointer events.
//! Unused avatar-preview/world boundaries are inert; no grid or renderer runs.
#![allow(dead_code)]
extern crate self as aurora_render;
pub mod preview {
    #[derive(Clone,Default)] pub struct View {pub background:[f32;4],pub distance:f32}
    impl View {pub fn reset_camera(&mut self){}}
    pub fn paint(ui:&mut egui::Ui,_:egui::Id,_:(),_:&mut View,size:egui::Vec2)->egui::Response{ui.allocate_exact_size(size,egui::Sense::hover()).1}
}
mod twilight_dressing {pub fn model(_: &egui::Context)->Option<()>{None}}
mod theme {
    #[derive(Clone,Copy)] pub struct Palette {pub field:egui::Color32,pub ink:egui::Color32,pub warn:egui::Color32,pub violet_light:egui::Color32,pub violet_pale:egui::Color32,pub muted:egui::Color32,pub muted_dim:egui::Color32,pub amber:egui::Color32}
    #[derive(Default)] pub struct Theme;
    impl Theme {pub fn apply(&self,_:&egui::Context,_:f32){}pub fn palette(&self)->Palette{Palette{field:egui::Color32::BLACK,ink:egui::Color32::WHITE,warn:egui::Color32::RED,violet_light:egui::Color32::LIGHT_BLUE,violet_pale:egui::Color32::LIGHT_BLUE,muted:egui::Color32::GRAY,muted_dim:egui::Color32::DARK_GRAY,amber:egui::Color32::YELLOW}}}
}
mod appearance {pub mod items {pub fn point_name(name:&str)->&str{name}}}
mod world {
    use std::collections::HashMap;
    pub struct Point {pub hud:bool}
    pub struct Library {pub attach_points:HashMap<u8,Point>,pub attach_names:HashMap<u8,String>}
    pub struct Item {pub name:String}
    pub struct Inventory {pub items:HashMap<uuid::Uuid,Item>}
    pub struct Names;impl Names {pub fn get(&self,_:&uuid::Uuid)->Option<&str>{None}}
    pub struct Rlva;impl Rlva {pub fn has(&self,_:&str)->bool{false}}
    pub struct World {pub avatar_lib:Library,pub inventory:Inventory,pub temp_attachment_names:Names,pub rlva:Rlva}
    impl World {pub fn worn_attachment_points(&self)->HashMap<uuid::Uuid,u8>{HashMap::new()}pub fn rlva_studio_refused(&self)->bool{false}}
}
mod ui {pub mod widgets {pub mod elide_tests {
    pub struct Text {pub source:String,pub rect:egui::Rect}
    pub struct Frames {pub ctx:egui::Context,frame:usize}
    impl Frames {
        pub fn new()->Self{Self{ctx:egui::Context::default(),frame:0}}
        pub fn run(&mut self,events:Vec<egui::Event>,mut body:impl FnMut(&mut egui::Ui))->Vec<Text>{
            self.frame+=1;
            let output=self.ctx.run_ui(egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1280.0,900.0))),time:Some(self.frame as f64/60.0),events,..Default::default()},|ui|body(ui));
            fn collect(shape:&egui::Shape,labels:&mut Vec<Text>){match shape{egui::Shape::Vec(shapes)=>{for s in shapes{collect(s,labels);}},egui::Shape::Text(t)=>labels.push(Text{source:t.galley.text().to_owned(),rect:egui::Rect::from_min_size(t.pos,t.galley.size())}),_=>{}}}
            let mut labels=Vec::new();for shape in output.shapes{collect(&shape.shape,&mut labels);}labels
        }
    }
}}}
#[path="../upstream/crates/aurora-viewer/src/ui/twilight_equipment.rs"] mod actual_equipment;


mod graphics_safety {
    static SAFE:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(true);
    pub struct Limits {pub photo_boost:bool}
    pub fn current()->Limits {Limits{photo_boost:SAFE.load(std::sync::atomic::Ordering::Relaxed)}}
    pub fn set(value:bool){SAFE.store(value,std::sync::atomic::Ordering::Relaxed);}
}
mod widgets {pub fn switch(ui:&mut egui::Ui,_:&crate::theme::Palette,on:&mut bool)->egui::Response{ui.checkbox(on,"")}}
#[path="../overlay/workflow_controls.rs"] mod twilight_workflow_controls;
mod layout {pub fn work_area(ctx:&egui::Context)->egui::Rect{ctx.content_rect()}}
mod surface_opacity {pub fn window(_:&egui::Context,_:&str,_:bool)->f32{1.0}pub fn fade_after<T>(_:&egui::Context,_:egui::LayerId,_:T,_:&crate::theme::Palette,_:f32){}}
mod twilight_fae {
    pub fn surface(_:&crate::theme::Palette)->egui::Frame{egui::Frame::new()}
    pub fn button(ui:&mut egui::Ui,_:&crate::theme::Palette,label:&str,size:egui::Vec2,_:bool)->egui::Response{ui.add_sized(size,egui::Button::new(label))}
    pub fn border_with_opacity(_:&egui::Context,_:egui::LayerId,_:egui::Rect,_:f32){}
}
mod twilight_art {pub fn header(_:&mut egui::Ui){}}
#[path="../overlay/twilight_screen.rs"]mod twilight_screen;
#[path="../overlay/workspace_layout.rs"]mod twilight_workspace_layout;
#[cfg(test)]mod appearance_presence {
    use super::*;
    #[test]fn inventory_appearance_draws_controls_and_loading_state_when_avatar_is_not_ready(){
        let mut frames=ui::widgets::elide_tests::Frames::new();let p=theme::Theme::default().palette();
        for frame in 0..5 {
            twilight_screen::publish(&frames.ctx,true,Some(0));
            let text=frames.run(vec![],|ui|{let mut open=true;twilight_screen::show(ui.ctx(),&p,&mut open,"inventory",|ui|twilight_workspace_layout::inventory_slot(ui));twilight_screen::show(ui.ctx(),&p,&mut open,"appearance",|ui|{assert!(ui.available_height()>200.0);actual_equipment::draw(ui,&p);});});
            if frame<2 {continue;}
            assert!(text.iter().any(|t|t.source.contains("Attachments:")),"appearance controls missing: {:?}",text.iter().map(|t|&t.source).collect::<Vec<_>>());
            assert!(text.iter().any(|t|t.source.contains(aurora_i18n::tr!("twilight-appearance-loading"))),"must show a loading state instead of an empty preview");
        }
    }
}
