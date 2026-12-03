//! Run the actual prim/mesh/texture export eligibility tests without a grid.
#![allow(dead_code)]
extern crate self as aurora_net;
extern crate self as aurora_prim;
extern crate self as uuid;
extern crate self as glam;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Hash,PartialOrd,Ord)] pub struct Uuid(u128);
impl Uuid {pub const fn from_u128(n:u128)->Self{Self(n)}pub const fn nil()->Self{Self(0)}pub fn is_nil(&self)->bool{self.0==0}}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Vec3(f32,f32,f32);
impl Vec3 {pub const ONE:Self=Self(1.0,1.0,1.0);pub const fn new(x:f32,y:f32,z:f32)->Self{Self(x,y,z)}pub fn splat(n:f32)->Self{Self(n,n,n)}pub fn max_element(self)->f32{self.0.max(self.1).max(self.2)}}
pub mod inventory {#[derive(Default)] pub struct InvItem {pub id:crate::Uuid,pub name:String,pub asset_id:crate::Uuid,pub owner:crate::Uuid,pub creator:crate::Uuid,pub owner_mask:u32,pub everyone_mask:u32,pub group_owned:bool}}
pub mod build {pub mod perm {pub const EXPORT:u32=1<<16;}}
pub mod te {pub const BLANK_TEXTURE:crate::Uuid=crate::Uuid::from_u128(0xffff);}
mod world {pub mod inventory {
    #[derive(Default)] pub struct Inventory {pub owner:uuid::Uuid,pub items:std::collections::HashMap<uuid::Uuid,aurora_net::inventory::InvItem>}
    pub mod actions {
        use aurora_net::inventory::InvItem;
        pub const COPY:u32=0x8000;pub const MODIFY:u32=0x4000;pub const TRANSFER:u32=0x2000;pub const FULL:u32=COPY|MODIFY|TRANSFER;
        pub const EXPORT:u32=aurora_net::build::perm::EXPORT;
        #[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ExportGrid {SecondLife,OpenSim{export_supported:bool}}
        // Boundary double for the inventory rule (unchanged by this patch).
        pub fn asset_export_allowed(item:&InvItem,agent:uuid::Uuid,grid:ExportGrid)->bool {
            match grid {ExportGrid::OpenSim{export_supported:true}=>{let mask=if item.owner==agent && !item.group_owned{item.owner_mask}else{item.everyone_mask};mask&EXPORT!=0},_=>!agent.is_nil() && item.creator==agent}
        }
    }
}}
#[path="../upstream/crates/aurora-viewer/src/build/export/rights.rs"] mod actual_export_rules;
