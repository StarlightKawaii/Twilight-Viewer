#![allow(dead_code)]
use serde::{Serialize,Deserialize};use glam::{Mat4,Vec4};
const DEFAULT_FOV:f32=std::f32::consts::FRAC_PI_3;
include!(env!("TWILIGHT_CAMERA_TYPES"));
include!(env!("TWILIGHT_BODY_MIGRATION"));
struct ProjectionCamera{near:f32,fov_y:f32}
include!(env!("TWILIGHT_CAMERA_PROJECTION"));
#[test]fn body_defaults_on_once_and_manual_off_survives_a_reload(){assert!(CameraSettings::default().show_avatar_in_mouselook);let mut old:CameraSettings=serde_json::from_str(r#"{"show_avatar_in_mouselook":false}"#).unwrap();assert!(!old.twilight_body_default_applied);assert!(first_person_body_default(&mut old.show_avatar_in_mouselook,&mut old.twilight_body_default_applied));assert!(old.show_avatar_in_mouselook);old.show_avatar_in_mouselook=false;let mut loaded:CameraSettings=serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap();assert!(!first_person_body_default(&mut loaded.show_avatar_in_mouselook,&mut loaded.twilight_body_default_applied));assert!(!loaded.show_avatar_in_mouselook);}
#[test]fn desktop_and_photo_projections_keep_mesh_at_three_centimetres_visible(){let cam=ProjectionCamera{near:include!(env!("TWILIGHT_CAMERA_NEAR")),fov_y:DEFAULT_FOV};assert_eq!(cam.near,0.02);for proj in [cam.proj(16.0/9.0),cam.photo_proj(1.0,16.0/9.0)]{for depth in [0.03,0.1,10.0,1024.0]{let p=proj*Vec4::new(0.0,0.0,-depth,1.0);assert!(p.is_finite());assert!(p.z>=0.0&&p.z<=p.w,"at {depth}m: {p:?}");}}let old=ProjectionCamera{near:0.1,..cam};let p=old.proj(1.0)*Vec4::new(0.0,0.0,-0.03,1.0);assert!(p.z>p.w,"reproduce old close-mesh cutoff");}
