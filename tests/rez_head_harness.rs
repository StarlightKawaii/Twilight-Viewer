//! Production head placement and rez wire contract, without a grid.
#![allow(dead_code)]
use uuid::Uuid;use glam::{Vec3,Quat};use std::time::Instant;
mod types {pub type RegionHandle=u64;}
mod inventory {
    use uuid::Uuid;
    include!(env!("TWILIGHT_REZ_ITEM"));
    pub mod operations {use super::InvItem;use uuid::Uuid;include!(env!("TWILIGHT_REZ_CHECKSUM"));}
    pub mod rez {include!(env!("TWILIGHT_REZ_SOURCE"));}
}
mod operations {pub use super::inventory::operations::*;}
struct Objects;
impl Objects {fn index_of_uuid(&self,_:&Uuid)->Option<usize>{Some(0)}}
struct World {objects:Objects,root:Vec3,head:Option<Vec3>}
struct Scene{twilight_name_tag_offset:f32}
include!(env!("TWILIGHT_HEAD_ANCHOR"));
impl Scene {
    fn object_transform(w:&World,_:usize,_:Instant,_:usize)->Option<(Vec3,Quat,bool)>{Some((w.root,Quat::IDENTITY,false))}
    fn head_world(&self,w:&World,_:&Uuid,_:Instant)->Option<Vec3>{w.head}
    head_anchor!();
}
#[test] fn name_tags_follow_small_seated_leaning_and_tall_heads() {
    let scene=Scene{twilight_name_tag_offset:0.0};let root=Vec3::new(10.0,20.0,0.7);
    for offset in [Vec3::new(0.0,0.0,0.18),Vec3::new(0.2,0.0,-0.1),Vec3::new(0.0,0.0,1.2),Vec3::new(0.6,0.3,0.4)] {
        let world=World{objects:Objects,root,head:Some(root+offset)};
        let tag=scene.name_tag_anchor(&world,&Uuid::nil(),root,Instant::now());assert!(tag.abs_diff_eq(root+offset+Vec3::Z*0.18,1e-5));
        let shifted=scene.name_tag_anchor(&world,&Uuid::nil(),root+Vec3::X*2.0,Instant::now());assert!((shifted-tag).abs_diff_eq(Vec3::X*2.0,1e-5));
    }
    let world=World{objects:Objects,root,head:Some(Vec3::splat(f32::NAN))};assert!(scene.name_tag_anchor(&world,&Uuid::nil(),root,Instant::now()).is_finite());
}
#[test] fn mesh_surface_uses_firestorm_ray_and_preserves_group_and_no_copy_contract() {
    use inventory::{InvItem,rez::{RezInventory,FromNotecard}};
    let r=RezInventory{handle:1,group:Uuid::from_u128(12),item:InvItem{group_id:Uuid::from_u128(13),owner_mask:0x4000,next_owner_mask:0x2000,..Default::default()},ray_start:Vec3::new(-20.0,120.0,70.0),ray_end:Vec3::new(30.0,40.0,55.0),target:Uuid::from_u128(14),selected:false,remove:true,source_folder:Uuid::nil(),from_task:Uuid::nil(),notecard:None};
    let m=r.message(Uuid::nil(),Uuid::nil());assert_eq!(m.rez_data.ray_end.to_array(),(2.0*r.ray_end-r.ray_start).to_array());assert_eq!(m.rez_data.bypass_raycast,0);assert!(!m.rez_data.ray_end_is_intersection);assert_eq!(m.rez_data.ray_target_id,r.target);assert_eq!(m.agent_data.group_id,r.group);assert_eq!(m.inventory_data.group_id,r.item.group_id);assert!(m.rez_data.remove_item);assert_eq!(m.inventory_data.owner_mask,r.item.owner_mask);
    let m=r.notecard_message(Uuid::nil(),Uuid::nil(),FromNotecard{notecard:Uuid::from_u128(55),object:Uuid::nil()});assert!(!m.rez_data.ray_end_is_intersection);assert_eq!(m.rez_data.bypass_raycast,0);assert_eq!(m.rez_data.ray_end.to_array(),(2.0*r.ray_end-r.ray_start).to_array());
}
extern crate self as aurora_net;
pub type RegionHandle=u64;
mod destination_groups {
    use uuid::Uuid;use glam::Vec3;
    struct Groups{active:Uuid,members:Vec<Uuid>}
    impl Groups{fn is_member(&self,id:&Uuid)->bool{self.members.contains(id)}}
    struct Parcel{group_id:Uuid}
    struct World{groups:Groups,destination:Option<(u64,Parcel)>}
    include!(env!("TWILIGHT_REZ_GROUP_FUNCTION"));
    impl World {
        fn known_parcel_at(&self,handle:u64,local:Vec3,_:Option<&Parcel>)->Option<&Parcel>{self.destination.as_ref().filter(|(h,_)|*h==handle && local.x>=0.0 && local.x<256.0).map(|(_,p)|p)}
        destination_group!();
    }
    #[test]fn destination_group_is_used_only_when_known_and_we_are_a_member(){
        let active=Uuid::from_u128(81);let land=Uuid::from_u128(82);let outsider=Uuid::from_u128(83);
        let mut w=World{groups:Groups{active,members:vec![land]},destination:Some((9,Parcel{group_id:land}))};
        assert_eq!(w.group_for_rez_at(true,9,Vec3::new(20.0,20.0,900.0)),land);
        assert_eq!(w.group_for_rez_at(false,9,Vec3::new(20.0,20.0,900.0)),active);
        assert_eq!(w.group_for_rez_at(true,10,Vec3::new(20.0,20.0,900.0)),active);
        w.destination=Some((9,Parcel{group_id:outsider}));assert_eq!(w.group_for_rez_at(true,9,Vec3::new(20.0,20.0,900.0)),active);
    }
}
mod full_object_metadata {
    use uuid::Uuid;use aurora_msg::{msgs,field_str};
    include!(env!("TWILIGHT_OBJECT_PROPS_TYPE"));
    include!(env!("TWILIGHT_OBJECT_PROPS_PARSER"));
    #[test]fn full_properties_supply_creator_while_the_family_reply_cannot(){
        let object=Uuid::from_u128(100);let creator=Uuid::from_u128(101);let owner=Uuid::from_u128(102);
        let full=msgs::ObjectProperties{object_data:vec![msgs::object_properties::ObjectData{object_id:object,creator_id:creator,owner_id:owner,name:aurora_msg::str_field("Mesh stage"),..Default::default()}]};
        let result=parse_properties(&full);assert!(result[0].full);assert_eq!(result[0].creator_id,creator);assert_eq!(result[0].owner_id,owner);assert_eq!(result[0].name,"Mesh stage");
        let mut family=msgs::ObjectPropertiesFamily::default();family.object_data.object_id=object;family.object_data.owner_id=owner;family.object_data.name=aurora_msg::str_field("Mesh stage");
        let result=parse_family(&family);assert!(!result.full);assert!(result.creator_id.is_nil());assert_eq!(result.owner_id,owner);
    }
}
