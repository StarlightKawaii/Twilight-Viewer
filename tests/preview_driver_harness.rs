//! Production selection/job controller with inert streamer/network boundaries.
#![allow(dead_code)]
extern crate self as aurora_net;extern crate self as aurora_assets;
use std::{sync::{Arc,atomic::{AtomicUsize,Ordering}},collections::HashMap};use uuid::Uuid;
pub mod inventory {pub struct InvItem{pub id:uuid::Uuid,pub asset_id:uuid::Uuid,pub asset_type:i32,pub held:u32}}
pub struct MeshFace{positions:Vec<[f32;3]>,normals:Vec<[f32;3]>,uvs:Vec<[f32;2]>,indices:Vec<u16>}
impl MeshFace{fn is_empty(&self)->bool{self.positions.is_empty()}}
pub fn decode_mesh_lod(_: &[u8])->Result<Vec<MeshFace>,()>{Ok(vec![MeshFace{positions:vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]],normals:vec![],uvs:vec![],indices:vec![0,1,2]}])}
mod world {
    pub mod inventory {
        use super::super::*;
        pub struct Inventory{pub items:HashMap<Uuid,crate::inventory::InvItem>,pub preview:bool}
        impl Inventory{pub fn can_preview(&self,_:i32)->bool{self.preview}}
        pub mod actions {
            use super::*;pub const FULL:u32=0xe000;
            pub fn held(_: &Inventory,it:&crate::inventory::InvItem)->u32{it.held}
            pub fn original(inv:&Inventory,id:Uuid)->Option<Uuid>{inv.items.contains_key(&id).then_some(id)}
        }
    }
    pub struct World{pub inventory:inventory::Inventory,pub avatar_lib:std::sync::Arc<()>,pub worn:bool,pub revision:u64,pub studio:bool}
    impl World{pub fn rlva_studio_refused(&self)->bool{self.studio}pub fn worn_attachment(&self,_:&uuid::Uuid)->Option<usize>{self.worn.then_some(5)}pub fn server_visual_params(&self)->&[u8]{&[]}}
}
mod scene {
    pub mod meshes {#[derive(Clone)]pub struct MeshView;impl MeshView{pub fn lod_section(&self,_:usize)->Option<&[u8]>{Some(&[1])}}}
    pub struct Meshes{pub ready:bool,pub failed:bool,pub wants:usize,pub unwants:usize}
    impl Meshes{pub fn want(&mut self,_:uuid::Uuid,_:usize){self.wants+=1;}pub fn unwant(&mut self,_:&uuid::Uuid){self.unwants+=1;}pub fn failed(&self,_:&uuid::Uuid)->bool{self.failed}pub fn view(&self,_:&uuid::Uuid)->Option<meshes::MeshView>{self.ready.then_some(meshes::MeshView)}}
    pub struct Jobs{pub count:std::sync::Arc<std::sync::atomic::AtomicUsize>}
    impl Jobs{pub fn run(&self,f:impl FnOnce()+Send+'static){self.count.fetch_add(1,std::sync::atomic::Ordering::Relaxed);f();}}
    pub struct Scene{pub meshes:Meshes,pub jobs:Jobs}
}
mod shape_editor {pub mod preview {
    pub struct InventoryPreviewInput{pub key:u64}
    impl InventoryPreviewInput{pub fn capture(w:&crate::world::World,_:&crate::scene::Scene,_:usize)->Option<Self>{Some(Self{key:w.revision})}pub fn prepare(self,_:&(),_:&[u8])->Result<std::sync::Arc<aurora_render::preview::Model>,&'static str>{Err("twilight-asset-too-complex")}}
}}
#[path="../upstream/crates/aurora-viewer/src/asset_safety.rs"]mod asset_safety;
mod production {
    include!(env!("TWILIGHT_PREVIEW_DRIVER"));
    impl AssetPreview{pub(crate) fn tick(&mut self,w:&World,s:&mut Scene,c:&egui::Context,id:Uuid){self.checked=Instant::now()-Duration::from_secs(2);self.update(w,s,c,Some(id),true);}}
}
fn setup(kind:i32,asset:u128)->(world::World,scene::Scene,Uuid,egui::Context){
    let id=Uuid::from_u128(asset+1);let item=inventory::InvItem{id,asset_id:Uuid::from_u128(asset),asset_type:kind,held:0xe000};
    (world::World{inventory:world::inventory::Inventory{items:HashMap::from([(id,item)]),preview:true},avatar_lib:Arc::new(()),worn:true,revision:1,studio:false},scene::Scene{meshes:scene::Meshes{ready:false,failed:false,wants:0,unwants:0},jobs:scene::Jobs{count:Arc::new(AtomicUsize::new(0))}},id,egui::Context::default())
}
#[test]fn a_failed_download_can_recover_and_quarantine_still_hides_the_preview(){
    let(w,mut s,id,c)=setup(49,0xabc000);let asset=w.inventory.items[&id].asset_id;let mut driver=production::AssetPreview::default();s.meshes.failed=true;
    driver.tick(&w,&mut s,&c,id);assert_eq!(production::ready(&c,id,asset).unwrap().message,"twilight-asset-unavailable");assert_eq!(s.meshes.wants,1);
    s.meshes.failed=false;s.meshes.ready=true;driver.tick(&w,&mut s,&c,id);driver.tick(&w,&mut s,&c,id);assert!(production::ready(&c,id,asset).unwrap().model.is_some());assert_eq!(s.jobs.count.load(Ordering::Relaxed),1);
    asset_safety::flag(asset_safety::Kind::Mesh,asset.as_u128(),"test refusal");driver.tick(&w,&mut s,&c,id);assert!(production::ready(&c,id,asset).unwrap().model.is_none());assert_eq!(s.meshes.unwants,1);
    asset_safety::unblock(asset_safety::Kind::Mesh,asset.as_u128());driver.tick(&w,&mut s,&c,id);driver.tick(&w,&mut s,&c,id);assert!(production::ready(&c,id,asset).unwrap().model.is_some());assert_eq!(s.meshes.wants,2);
}
#[test]fn stable_refused_object_snapshots_do_not_repeat_expensive_jobs(){
    let(mut w,mut s,id,c)=setup(6,0xabc100);let mut driver=production::AssetPreview::default();
    for _ in 0..6 {driver.tick(&w,&mut s,&c,id);}
    assert_eq!(s.jobs.count.load(Ordering::Relaxed),1);
    w.revision+=1;driver.tick(&w,&mut s,&c,id);driver.tick(&w,&mut s,&c,id);assert_eq!(s.jobs.count.load(Ordering::Relaxed),2);
    w.inventory.preview=false;driver.tick(&w,&mut s,&c,id);assert!(production::ready(&c,id,w.inventory.items[&id].asset_id).is_none());
}
