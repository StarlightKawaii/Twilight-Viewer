//! Native avatar preview jobs with offline, deterministic asset boundaries.
#![allow(dead_code)]
use std::{sync::{Arc,atomic::{AtomicUsize,Ordering}},collections::HashMap};
use aurora_render::preview::{Model,Part,Vertex,Material};use glam::{Vec3,Mat4,Quat};use uuid::Uuid;
fn model(ready:bool)->Arc<Model>{Arc::new(Model{parts:if ready{vec![Part{diagnostic:false,vertices:vec![Vertex::new([0.0,0.0,0.0],[0.0,0.0,1.0],[0.0,0.0]);3].into(),indices:vec![0,1,2].into(),textures:Default::default(),material:Material::default(),skin:None}]}else{vec![]},center:Vec3::ZERO,radius:1.0})}
#[path="../overlay/appearance_presence.rs"]mod appearance_presence;
mod world {
    use super::*;
    #[derive(Clone)]pub struct Rig{pub names:HashMap<String,usize>}
    #[derive(Clone)]pub struct Library{pub rig:Rig}
    pub struct Objects;impl Objects{pub fn index_of_uuid(&self,_:&Uuid)->Option<usize>{Some(0)}}
    pub struct World{pub objects:Objects,pub agent_id:Uuid,pub avatar_lib:Arc<Library>,pub ready:bool,pub revision:u64,pub blocked:bool,pub pose:(Vec<Quat>,Vec<Vec3>)}
    impl World{pub fn rlva_studio_refused(&self)->bool{self.blocked}pub fn server_visual_params(&self)->&[u8]{&[]}}
}
mod scene {
    use super::*;pub struct Jobs{pub count:AtomicUsize}impl Jobs{pub fn run(&self,job:impl FnOnce()+Send+'static){self.count.fetch_add(1,Ordering::Relaxed);job();}}
    pub struct Scene{pub jobs:Jobs}
}
mod shape_editor {pub mod preview {
    use super::super::*;
    pub struct Input{pub key:u64,pub ignored:[u64;2],ready:bool,pose:(Vec<Quat>,Vec<Vec3>)}pub struct Snapshot{pub ready:bool,pub pose:(Vec<Quat>,Vec<Vec3>)}pub struct TwilightPrims{pub key:u64}
    impl Input{pub fn capture(world:&world::World,_:&scene::Scene)->Self{Self{key:world.revision,ignored:[0;2],ready:world.ready,pose:world.pose.clone()}}pub fn prepare(self,previous:Option<Arc<Snapshot>>)->Snapshot{Snapshot{ready:self.ready,pose:previous.filter(|snapshot|!snapshot.pose.0.is_empty()).map(|snapshot|snapshot.pose.clone()).unwrap_or(self.pose)}}}
    include!(env!("TWILIGHT_PREVIEW_T_POSE"));
    impl Snapshot{pub fn model(&self,_:&world::Library,_:&[u8],_:&(),_:usize,_:f32)->Arc<Model>{assert!(self.pose.0.is_empty()&&self.pose.1.is_empty(),"body and rigged meshes must use shaped rest pose");crate::model(self.ready)}pub fn twilight_joint_world(&self,_:&world::Library,_:&[u8])->Vec<Mat4>{assert!(self.pose.0.is_empty()&&self.pose.1.is_empty(),"rigid attachments must use the same rest pose");vec![Mat4::IDENTITY;2]}}
    impl TwilightPrims{pub fn capture(_:&world::World,_:&scene::Scene)->Self{Self{key:0}}pub fn prepare(&self,_:&world::Library,_:&[Mat4])->Vec<Part>{vec![]}}
}}
mod production {
    include!(env!("TWILIGHT_DRESSING_SOURCE"));
    impl Dressing{pub fn tick(&mut self,w:&World,s:&mut Scene,c:&egui::Context){self.checked=Instant::now()-Duration::from_secs(3);self.update(w,s,c,true);}}
}
fn setup()->(world::World,scene::Scene,egui::Context){(world::World{objects:world::Objects,agent_id:Uuid::from_u128(1),avatar_lib:Arc::new(world::Library{rig:world::Rig{names:HashMap::new()}}),ready:false,revision:1,blocked:false,pose:(vec![Quat::from_rotation_x(1.2)],vec![Vec3::new(0.0,0.0,0.5)])},scene::Scene{jobs:scene::Jobs{count:AtomicUsize::new(0)}},egui::Context::default())}
#[test]fn appearance_t_pose_never_changes_the_live_avatar_or_shared_library(){let(mut w,mut s,c)=setup();w.ready=true;let live=w.pose.clone();let library=w.avatar_lib.clone();let mut driver=production::Dressing::default();driver.tick(&w,&mut s,&c);driver.update(&w,&mut s,&c,true);assert!(production::model(&c).is_some());assert_eq!(w.pose,live);assert!(Arc::ptr_eq(&w.avatar_lib,&library));w.pose.0[0]=Quat::from_rotation_z(2.0);w.revision+=1;let dancing=w.pose.clone();driver.tick(&w,&mut s,&c);driver.update(&w,&mut s,&c,true);assert_eq!(w.pose,dancing,"live animation stays independent during preview refresh");}
#[test]fn empty_models_do_not_become_a_permanent_blank_preview(){let(mut w,mut s,c)=setup();let mut driver=production::Dressing::default();driver.tick(&w,&mut s,&c);driver.update(&w,&mut s,&c,true);assert!(production::model(&c).is_none());assert_eq!(s.jobs.count.load(Ordering::Relaxed),1);driver.update(&w,&mut s,&c,true);assert_eq!(s.jobs.count.load(Ordering::Relaxed),1,"empty retries are bounded");w.ready=true;driver.tick(&w,&mut s,&c);driver.update(&w,&mut s,&c,true);assert!(production::model(&c).is_some(),"same asset key must recover after an empty result");}
#[test]fn a_temporary_empty_refresh_keeps_the_previous_visible_avatar(){let(mut w,mut s,c)=setup();w.ready=true;let mut driver=production::Dressing::default();driver.tick(&w,&mut s,&c);driver.update(&w,&mut s,&c,true);let before=production::model(&c).unwrap();w.ready=false;w.revision+=1;driver.tick(&w,&mut s,&c);driver.update(&w,&mut s,&c,true);assert!(Arc::ptr_eq(&before,&production::model(&c).unwrap()));w.blocked=true;driver.update(&w,&mut s,&c,true);assert!(production::model(&c).is_none(),"RLVa still removes the preview");}
#[test]fn a_reloaded_avatar_library_rebuilds_an_otherwise_unchanged_snapshot(){let(mut w,mut s,c)=setup();w.ready=true;let mut driver=production::Dressing::default();driver.tick(&w,&mut s,&c);driver.update(&w,&mut s,&c,true);driver.tick(&w,&mut s,&c);assert_eq!(s.jobs.count.load(Ordering::Relaxed),1);w.avatar_lib=Arc::new((*w.avatar_lib).clone());driver.tick(&w,&mut s,&c);assert_eq!(s.jobs.count.load(Ordering::Relaxed),2);}
