//! Actual bounded object-reference scan; world/GPU records are inert fixtures.
#![allow(dead_code)]
extern crate self as aurora_net;extern crate self as aurora_prim;
use std::{collections::{HashMap,HashSet},time::{Duration,Instant}};use uuid::Uuid;
pub mod build {#[derive(Default)]pub struct ObjectProps{pub full:bool,pub creator_id:uuid::Uuid,pub owner_id:uuid::Uuid,pub name:String}}
pub mod te {pub const MAX_TES:usize=32;}
#[path="../overlay/blocked_lookup.rs"]mod blocked_lookup;
mod asset_safety {#[derive(Clone,Copy,Hash,Eq,PartialEq)]pub enum Kind{Texture,Mesh}}
#[derive(Clone,Copy)]struct Sculpt{texture:Uuid}
#[derive(Clone,Copy)]struct Volume{mesh:bool,sculpt:Option<Sculpt>}
impl Volume{fn is_mesh(&self)->bool{self.mesh}}
struct Render{textures:Vec<Uuid>}
struct Object{full_id:Uuid,volume:Volume,render:Render,texture:Uuid,concealed:bool}
struct TextureFace{texture:Uuid}
impl Object{fn visual_volume(&self)->Volume{self.volume}fn visual_texture_face(&self,_:usize)->TextureFace{TextureFace{texture:self.texture}}}
struct ObjectStore{slots:Vec<Option<Object>>}
include!(env!("TWILIGHT_SLOT_COUNT"));
impl ObjectStore{slot_count!();fn get(&self,i:usize)->Option<&Object>{self.slots.get(i).and_then(Option::as_ref)}fn len(&self)->usize{self.slots.iter().flatten().count()}}
struct World{objects:ObjectStore}
impl World{fn concealed(&self,i:usize)->bool{self.objects.get(i).is_some_and(|o|o.concealed)}}
struct Face{tex_id:Uuid,aux_tex:[Uuid;3]}
struct Gpu{tex_ids:Vec<Uuid>,faces:Vec<Face>}
struct GpuSlots{slots:Vec<Option<Gpu>>}
impl GpuSlots{fn get(&self,i:usize)->Option<&Gpu>{self.slots.get(i).and_then(Option::as_ref)}}
struct Scene{gpu:GpuSlots}
struct Record{kind:asset_safety::Kind,id:u128,objects:Vec<Uuid>}
struct App{world:World,scene:Scene,twilight_safety_records:Vec<Record>}
include!(env!("TWILIGHT_BLOCK_LINKS"));
impl App{block_links!();}
fn object(id:u128,mesh:Option<u128>,texture:u128,concealed:bool)->Object{Object{full_id:Uuid::from_u128(id),volume:Volume{mesh:mesh.is_some(),sculpt:mesh.map(|id|Sculpt{texture:Uuid::from_u128(id)})},render:Render{textures:vec![]},texture:Uuid::from_u128(texture),concealed}}
#[test]fn original_te_and_mesh_data_identify_blocked_items_without_a_gpu_face(){
    use asset_safety::Kind;
    let mut slots:Vec<_>=(0..12).map(|_|None).collect();slots[8]=Some(object(108,Some(8),0,false));slots[10]=Some(object(110,None,10,false));slots[11]=Some(object(111,Some(11),0,true));
    let records=vec![Record{kind:Kind::Mesh,id:8,objects:vec![]},Record{kind:Kind::Texture,id:10,objects:vec![]},Record{kind:Kind::Mesh,id:11,objects:vec![]}];
    let mut app=App{world:World{objects:ObjectStore{slots}},scene:Scene{gpu:GpuSlots{slots:vec![]}},twilight_safety_records:records};
    assert_eq!(app.world.objects.len(),3);assert_eq!(app.world.objects.twilight_slot_count(),12);
    let ctx=egui::Context::default();app.twilight_update_safety_links(&ctx);
    assert_eq!(app.twilight_safety_records[0].objects,vec![Uuid::from_u128(108)]);assert_eq!(app.twilight_safety_records[1].objects,vec![Uuid::from_u128(110)]);assert!(app.twilight_safety_records[2].objects.is_empty());
}
#[test]fn late_gpu_material_maps_can_fill_missing_object_names_on_a_later_pass(){
    use asset_safety::Kind;
    let mut app=App{world:World{objects:ObjectStore{slots:vec![Some(object(200,None,0,false))]}},scene:Scene{gpu:GpuSlots{slots:vec![]}},twilight_safety_records:vec![Record{kind:Kind::Texture,id:99,objects:vec![]}]};
    let ctx=egui::Context::default();app.twilight_update_safety_links(&ctx);assert!(app.twilight_safety_records[0].objects.is_empty());
    app.scene.gpu.slots.push(Some(Gpu{tex_ids:vec![],faces:vec![Face{tex_id:Uuid::nil(),aux_tex:[Uuid::from_u128(99),Uuid::nil(),Uuid::nil()]}]}));
    ctx.data_mut(|d|d.insert_temp(egui::Id::unique("twilight-block-link-idle"),Instant::now()-Duration::from_secs(2)));
    app.twilight_update_safety_links(&ctx);assert_eq!(app.twilight_safety_records[0].objects,vec![Uuid::from_u128(200)]);
}
