//! Production classifiers, texture conversion, blend sorting and complete shader validation.
#![allow(dead_code)]
use std::cmp::Ordering;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]enum AlphaKind{#[default]Opaque,Mask,Blend}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]enum Pass{Opaque,OpaqueTwoSided,Mask,MaskTwoSided,Blend,#[default]Hidden}
#[derive(Clone,Copy)]enum SystemPart{Body,Transparent}
mod aurora_render{pub mod textures{pub const TRANSPARENT:u32=2;}}
mod legacy_mat{pub mod alpha_mode{pub const NONE:u8=0;pub const BLEND:u8=1;pub const MASK:u8=2;pub const EMISSIVE:u8=3;}}
#[derive(Default)]struct FaceDraw{base_slot:u32,te_alpha:f32,pbr_alpha:Option<u8>,legacy_alpha:Option<u8>,legacy_glare:bool,two_sided:bool,system:Option<SystemPart>,glow:bool,rez_mist:bool}
include!(env!("TWILIGHT_ALPHA_METHODS"));
include!(env!("TWILIGHT_ALPHA_FUNCTIONS"));
#[derive(Clone,Copy)]struct RigOrder{skeleton:u32,face_detail:bool,point:u8,root:u32,local:u32}
include!(env!("TWILIGHT_RIG_CMP"));
#[derive(Clone,Copy)]struct DrawCmd{first_index:u32,record:u32}
struct BlendEntry{distance:f32,cmd:DrawCmd,glow:bool,double_sided:bool,rigged:bool,object:u32,face:u8,rig:Option<RigOrder>}
include!(env!("TWILIGHT_BLEND_SORT"));
fn face()->FaceDraw{FaceDraw{base_slot:7,te_alpha:1.0,..Default::default()}}
#[test]fn all_legacy_and_pbr_alpha_modes_keep_their_own_contracts(){
    for texture in [AlphaKind::Opaque,AlphaKind::Mask,AlphaKind::Blend] {
        for mode in [legacy_mat::alpha_mode::NONE,legacy_mat::alpha_mode::EMISSIVE] {
            let mut f=face();f.legacy_alpha=Some(mode);assert_eq!(classify(&f,texture),Pass::Opaque);
            f.te_alpha=0.5;assert_eq!(classify(&f,texture),Pass::Blend);f.te_alpha=0.0;assert_eq!(classify(&f,texture),Pass::Hidden);
        }
        let mut f=face();f.legacy_alpha=Some(legacy_mat::alpha_mode::MASK);assert_eq!(face_mode(&f,&[texture;8],&[true;8],false).0,Pass::Mask);
        f.legacy_alpha=Some(legacy_mat::alpha_mode::BLEND);assert_eq!(classify(&f,texture),if texture==AlphaKind::Opaque{Pass::Opaque}else{Pass::Blend});
        for alpha in [0.0,0.5,1.0] {
            let mut f=face();f.te_alpha=alpha;f.pbr_alpha=Some(0);assert_eq!(classify(&f,texture),Pass::Opaque);
            f.pbr_alpha=Some(2);assert_eq!(classify(&f,texture),Pass::Mask);
            f.pbr_alpha=Some(1);assert_eq!(classify(&f,texture),if alpha==0.0{Pass::Hidden}else{Pass::Blend});
        }
    }
}
#[test]fn binary_hud_textures_blend_while_explicit_masking_and_zero_alpha_stay_correct(){
    let alpha=[AlphaKind::Mask;8];let channel=[true;8];let mut f=face();
    assert_eq!(face_mode(&f,&alpha,&channel,true).0,Pass::Mask);
    assert_eq!(face_mode(&f,&alpha,&channel,false).0,Pass::Blend);
    f.two_sided=true;assert_eq!(face_mode(&f,&alpha,&channel,true).0,Pass::MaskTwoSided);assert_eq!(face_mode(&f,&alpha,&channel,false).0,Pass::Blend);
    f.legacy_alpha=Some(2);assert_eq!(face_mode(&f,&alpha,&channel,false).0,Pass::MaskTwoSided);
    f.te_alpha=0.0;assert_eq!(face_mode(&f,&alpha,&channel,false).0,Pass::Hidden);
}
#[test]fn grey_alpha_rgba_and_translucent_texels_survive_decode_classification(){
    assert_eq!(to_rgba(2,&[90,0,120,128,255,255],3),[90,90,90,0,120,120,120,128,255,255,255,255]);
    assert_eq!(classify_alpha(&[255,255,255,255]),AlphaKind::Opaque);
    assert_eq!(classify_alpha(&[255,255,255,0,255,255,255,255]),AlphaKind::Mask);
    assert_eq!(classify_alpha(&[255,255,255,0,255,255,255,128]),AlphaKind::Blend);
}
#[test]fn unified_above_water_sort_has_no_rigged_depth_prefix(){
    let make=|distance,rigged,object|BlendEntry{distance,rigged,object,cmd:DrawCmd{first_index:0,record:object},glow:false,double_sided:false,face:0,rig:None};
    let mut list=vec![make(10.0,true,1),make(30.0,false,2),make(20.0,false,3),make(40.0,true,4)];
    assert_eq!(sort(&mut list,false),0);assert_eq!(list.iter().map(|e|e.object).collect::<Vec<_>>(),[4,2,3,1]);
    assert_eq!(sort(&mut list,true),2);assert_eq!(list.iter().map(|e|e.object).collect::<Vec<_>>(),[4,1,2,3]);
}
#[test]fn complete_scene_shader_and_metal_attribute_variant_validate(){
    let source=include_str!(env!("TWILIGHT_SCENE_SHADER"));
    for source in [source.to_owned(),source.replace("@early_depth_test(force)","").replace("@early_depth_test(less_equal)","")] {
        let module=naga::front::wgsl::parse_str(&source).unwrap_or_else(|e|panic!("{}",e.emit_to_string(&source)));
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(),naga::valid::Capabilities::all()).validate(&module).unwrap_or_else(|e|panic!("{}",e.emit_to_string(&source)));
    }
}
