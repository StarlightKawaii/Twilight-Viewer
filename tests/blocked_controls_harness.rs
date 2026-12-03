//! Production unblock state and the same immutable GPU validation rules.
#[path="../upstream/crates/aurora-viewer/src/asset_safety.rs"] mod safety;
#[test] fn retry_clears_only_the_selected_refusal_and_revalidates_unsafe_data() {
    let a=u128::MAX-10;let b=u128::MAX-11;
    safety::flag(safety::Kind::Mesh,a,"first");safety::flag(safety::Kind::Texture,b,"other");let revision=safety::revision();
    assert!(safety::unblock(safety::Kind::Mesh,a));assert!(!safety::blocked(safety::Kind::Mesh,a));assert!(safety::blocked(safety::Kind::Texture,b));assert!(safety::revision()>revision);assert!(!safety::unblock(safety::Kind::Mesh,a));
    let reason=safety::mesh_reason(2_000_000,6_000_000,true).unwrap();safety::flag(safety::Kind::Mesh,a,reason);assert!(safety::blocked(safety::Kind::Mesh,a));
    assert_eq!(safety::simple_reason(safety::Kind::Mesh,reason),"twilight-block-reason-mesh");
    let zero=safety::texture_reason(0,512,0,1).unwrap();assert_eq!(safety::simple_reason(safety::Kind::Texture,zero),"twilight-block-reason-invalid");
    assert_eq!(safety::simple_reason(safety::Kind::Texture,"Renderer refused this texture upload"),"twilight-block-reason-gpu");
}
