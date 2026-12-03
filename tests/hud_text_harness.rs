//! Actual HUD draw/projection and parent-chain functions, inert scene/network boundaries.
#![allow(dead_code)]
use glam::Vec3;
use std::time::Instant;
mod settings { pub struct Settings { pub floating_text_opacity:f32 } }
#[derive(Clone)]
struct Object {full_id:u128,text:String,text_color:[u8;4],scale:Vec3,parent:Option<usize>,avatar:bool,point:u8,pos:Vec3,concealed:bool}
impl Object {fn is_avatar(&self)->bool{self.avatar} fn attachment_point(&self)->u8{self.point}}
struct Objects(Vec<Object>);
impl Objects {
    fn get(&self,i:usize)->Option<&Object>{self.0.get(i)}
    fn parent_of(&self,o:&Object)->Option<usize>{o.parent}
    fn index_of_uuid(&self,id:&u128)->Option<usize>{self.0.iter().position(|o|o.full_id==*id)}
    fn texted(&self)->impl Iterator<Item=(usize,&Object)>{self.0.iter().enumerate().filter(|(_,o)|!o.is_avatar()&&!o.text.is_empty())}
}
#[derive(Default)]struct Rlva{hidden:bool}
impl Rlva {fn hover_visible(&self,_:u128,_:bool)->bool{!self.hidden}}
struct World{objects:Objects,agent_id:u128,rlva:Rlva,zoom:f32}
#[macro_use]
mod extracted {
    include!(env!("TWILIGHT_HUD_ROOT_MACRO"));
}
impl World {
    include_hud_root!();
    fn concealed(&self,i:usize)->bool{self.objects.get(i).is_some_and(|o|o.concealed)}
    fn hud_scale(&self,_:usize)->f32{self.zoom}
}
#[path = "../upstream/crates/aurora-render/src/hud.rs"] pub mod hud_view;
mod scene {
    use super::*;
    pub use crate::hud_view as view;
    pub struct Gpu{pub hud:bool,pub owner_avatar:Option<usize>}
    pub struct Lists{pub hud_view:Option<view::HudView>}
    pub struct Scene{pub lists:Lists,pub gpu:Vec<Gpu>}
    impl Scene {
        pub fn object_transform(w:&World,i:usize,_:Instant,_:u32)->Option<(Vec3,glam::Quat,bool)>{
            let o=w.objects.get(i)?; Some((o.pos,glam::Quat::IDENTITY,w.hud_root(i).is_some()))
        }
    }
    include!(env!("TWILIGHT_HUD_DEPTH"));
    pub fn depth(w:&World)->Option<(f32,f32)>{hud_text_depth(w)}
}
mod ui {
    pub mod floating_text {
        pub fn paint(p:&egui::Painter,text:String,anchor:egui::Pos2,size:f32,color:egui::Color32,_:f32,_:Option<egui::Color32>){
            if color.a()>0 {p.text(anchor,egui::Align2::CENTER_CENTER,text,egui::FontId::proportional(size),color);}
        }
    }
    pub mod hud {
        use crate::{World,scene::Scene};use egui::{Color32,Pos2};use glam::Vec3;use std::time::Instant;
        fn hover_text(w:&World,id:u128,hud:bool,text:&str)->String{if w.rlva.hover_visible(id,hud){text.to_owned()}else{String::new()}}
        include!(env!("TWILIGHT_HUD_DRAW"));
    }
}
fn world()->World {
    let avatar=Object{full_id:1,text:String::new(),text_color:[0;4],scale:Vec3::ONE,parent:None,avatar:true,point:0,pos:Vec3::ZERO,concealed:false};
    let root=Object{full_id:2,parent:Some(0),point:31,avatar:false,..avatar.clone()};
    let child=Object{full_id:3,text:"Little Days name".into(),text_color:[255;4],scale:Vec3::splat(0.01),parent:Some(1),point:0,pos:Vec3::new(0.1,0.2,0.2),..root.clone()};
    World{objects:Objects(vec![avatar,root,child]),agent_id:1,rlva:Rlva::default(),zoom:1.0}
}
fn draw(w:&World,opacity:f32,gpu:Vec<scene::Gpu>)->Vec<egui::epaint::TextShape>{
    let ctx=egui::Context::default();let scene=scene::Scene{lists:scene::Lists{hud_view:Some(scene::view::HudView::new([800,600],1.0,-1.0,1.0))},gpu};
    let mut output=ctx.run_ui(egui::RawInput::default(),|ui|ui::hud::draw_attachments(ui.ctx(),w,&scene,&settings::Settings{floating_text_opacity:opacity}));
    output.textures_delta.clear(); output.shapes.into_iter().filter_map(|s|match s.shape{egui::Shape::Text(t)=>Some(t),_=>None}).collect()
}
#[test]fn text_only_child_does_not_require_a_gpu_mesh_or_flag(){
    let w=world();let drawn=draw(&w,1.0,vec![]);assert_eq!(drawn.len(),1);
    assert_eq!(drawn[0].galley.job.text,"Little Days name");assert!(scene::depth(&w).is_some());
    let stale=(0..3).map(|_|scene::Gpu{hud:false,owner_avatar:None}).collect();assert_eq!(draw(&w,1.0,stale).len(),1);
}
#[test]fn alpha_settings_and_restrictions_are_still_respected(){
    let mut w=world();let text=draw(&w,0.5,vec![]);assert_eq!(text[0].galley.job.sections[0].format.color.a(),128);
    assert!(draw(&w,0.0,vec![]).is_empty());
    w.objects.0[2].text_color[3]=0;assert!(draw(&w,1.0,vec![]).is_empty());assert!(scene::depth(&w).is_none());
    w.objects.0[2].text_color[3]=255;w.rlva.hidden=true;assert!(draw(&w,1.0,vec![]).is_empty());assert!(scene::depth(&w).is_none());
    w.rlva.hidden=false;w.objects.0[2].concealed=true;assert!(draw(&w,1.0,vec![]).is_empty());assert!(scene::depth(&w).is_none());
}
#[test]fn reparented_or_foreign_huds_do_not_leak_labels_from_stale_gpu_flags(){
    let mut w=world();w.objects.0[1].parent=None;assert!(draw(&w,1.0,vec![]).is_empty());
    w.objects.0[1].parent=Some(0);w.agent_id=99;assert!(draw(&w,1.0,vec![]).is_empty());assert!(scene::depth(&w).is_none());
}
