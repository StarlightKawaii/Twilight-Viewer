#![allow(dead_code)]
#[path="../overlay/asset_safety.rs"]mod asset_safety;
use glam::Vec3;
use uuid::Uuid;
use std::sync::atomic::{AtomicUsize,Ordering};
static PREPARED:AtomicUsize=AtomicUsize::new(0);
#[derive(Clone,Copy)]enum GeomKey{Mesh{id:Uuid,lod:u8},AvatarPart(u8),AvatarMorph{part:u8}}
struct FaceGeom{vertices:Vec<aurora_render::Vertex>,indices:Vec<u16>,skin:Option<Vec<aurora_render::SkinVertex>>}
type FaceData=Option<FaceGeom>;
struct StagingPool;
struct PreparedGeom;
impl PreparedGeom{fn new(_:Vec<FaceData>,_:Vec3,_:Vec3,_:bool,_:Option<&StagingPool>)->Self{PREPARED.fetch_add(1,Ordering::SeqCst);Self}}
enum JobResult{Geometry{key:GeomKey,geom:PreparedGeom,area:f32,grid_area:f32},GeometryFailed{key:GeomKey}}
include!(env!("TWILIGHT_GEOMETRY_GUARD"));
impl JobResult{include_geometry!();}
fn face(indices:Vec<u16>,bad_pos:bool)->FaceData{Some(FaceGeom{vertices:vec![aurora_render::Vertex::new([if bad_pos{f32::NAN}else{0.0},0.0,0.0],[0.0,0.0,1.0],[0.0,0.0]);3],indices,skin:None})}
#[test]fn malformed_meshes_are_quarantined_before_staging_and_valid_meshes_survive(){
 for (n,indices,bad) in [(1,vec![0,1,3],false),(2,vec![0,1,2],true),(3,vec![0,1],false)]{
  let id=Uuid::from_u128(500+n);let key=GeomKey::Mesh{id,lod:3};let before=PREPARED.load(Ordering::SeqCst);
  assert!(matches!(JobResult::geometry(key,(vec![face(indices,bad)],Vec3::ZERO,Vec3::ONE),(1.0,1.0),None),JobResult::GeometryFailed{..}));
  assert_eq!(PREPARED.load(Ordering::SeqCst),before);assert!(asset_safety::blocked(asset_safety::Kind::Mesh,id.as_u128()));
 }
 let key=GeomKey::Mesh{id:Uuid::from_u128(999),lod:3};
 assert!(matches!(JobResult::geometry(key,(vec![face(vec![0,1,2],false)],Vec3::ZERO,Vec3::ONE),(1.0,1.0),None),JobResult::Geometry{..}));
 // A deliberately empty LOD has no GPU data and is harmless.
 assert!(matches!(JobResult::geometry(key,(vec![],Vec3::splat(f32::INFINITY),Vec3::splat(f32::NEG_INFINITY)),(0.0,0.0),None),JobResult::Geometry{..}));
}
