//! Actual preview resource validation with the viewer's native model types.
#![allow(dead_code)]
use std::sync::Arc;
use aurora_render::preview::{Model,Part,Vertex,Image,Material};
use glam::Vec3;
const MAX_VERTICES:usize=250_000;const MAX_INDICES:usize=750_000;
include!(env!("TWILIGHT_PREVIEW_FUNCTIONS"));
fn part()->Part {Part{diagnostic:false,vertices:vec![Vertex::new([0.0,0.0,0.0],[0.0,0.0,1.0],[0.0,0.0]),Vertex::new([2.0,0.0,0.0],[0.0,0.0,1.0],[1.0,0.0]),Vertex::new([0.0,2.0,0.0],[0.0,0.0,1.0],[0.0,1.0])].into(),indices:vec![0,1,2].into(),textures:Default::default(),material:Material::default(),skin:None}}
#[test] fn model_fits_real_geometry_and_rejects_invalid_and_oversized_data() {
    let model=fit_parts(vec![part()]).unwrap();assert!(model.center.abs_diff_eq(Vec3::new(1.0,1.0,0.0),1e-5));assert!((model.radius-2f32.sqrt()).abs()<1e-5);
    let mut p=part();p.indices=vec![0,1,5].into();assert_eq!(fit_parts(vec![p]).err().unwrap(),"twilight-asset-invalid");
    let mut p=part();p.indices=vec![0,1].into();assert_eq!(fit_parts(vec![p]).err().unwrap(),"twilight-asset-invalid");
    let mut p=part();Arc::make_mut(&mut p.vertices)[0].uv[0]=f32::NAN;assert_eq!(fit_parts(vec![p]).err().unwrap(),"twilight-asset-invalid");
    let mut p=part();p.vertices=vec![p.vertices[0];MAX_VERTICES+1].into();assert_eq!(fit_parts(vec![p]).err().unwrap(),"twilight-asset-too-complex");
    assert_eq!(fit_parts(vec![]).err().unwrap(),"twilight-asset-empty");
}
#[test] fn uploaded_images_are_bounded_and_shared_maps_count_once() {
    let image=Arc::new(Image{size:[2048,1024],rgba:vec![127;2048*1024*4].into()});let image=limited_image(image).unwrap();assert_eq!(image.size,[512,256]);assert_eq!(image.rgba[3],127);
    assert!(limited_image(Arc::new(Image{size:[0,1],rgba:Arc::new([])})).is_none());assert!(limited_image(Arc::new(Image{size:[2,2],rgba:Arc::new([])})).is_none());
    let map=Arc::new(Image{size:[512,512],rgba:vec![255;512*512*4].into()});
    let mut p=part();p.textures[0]=Some(map.clone());assert!(fit_parts(vec![p;100]).is_ok());
    let parts=(0..65).map(|_|{let mut p=part();p.textures[0]=Some(Arc::new(Image{size:[512,512],rgba:vec![255;512*512*4].into()}));p}).collect();assert_eq!(fit_parts(parts).err().unwrap(),"twilight-asset-too-complex");
}
#[test] fn finite_vertices_cannot_make_an_infinite_camera_or_upload_bad_uniforms() {
    let mut p=part();Arc::make_mut(&mut p.vertices)[0].position=[f32::MAX,0.0,0.0];
    let result=fit_parts(vec![p]);
    assert!(result.is_err(),"extreme finite vertices must be refused before camera/GPU setup");
    let mut p=part();p.material.uv[0][0][0]=f32::NAN;
    assert!(fit_parts(vec![p]).is_err(),"bad UV uniforms must not reach the preview GPU");
    let mut p=part();p.indices=Arc::new([]);
    assert_eq!(fit_parts(vec![p]).err(),Some("twilight-asset-empty"));
}
