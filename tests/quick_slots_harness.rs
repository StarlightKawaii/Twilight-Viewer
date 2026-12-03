#![allow(dead_code)]
use std::ops::RangeInclusive;
mod settings {
    pub const DRAW_DISTANCE_MIN:f32=32.0;pub const DRAW_DISTANCE_MAX:f32=1024.0;
    #[derive(Default)]pub struct Settings{pub draw_distance:f32,pub max_particles:u32,pub avatar_physics_detail:f32,pub lod_factor:f32,pub max_avatars:u32,pub bandwidth_kbps:u32,pub twilight_name_tag_offset:i32,pub show_friend_name_tags:bool,pub show_other_name_tags:bool,pub temporary_name_tags:bool,pub show_own_name_tag:bool}
}
use settings::Settings;
include!(env!("TWILIGHT_QUICK_SLOTS"));
#[test]fn legacy_quick_rows_edit_real_fields_with_native_bounds(){let mut s=Settings::default();assert!(Slot::ROWS.contains(&Slot::TagsOffset));for (slot,value) in [(Slot::DrawDistance,256.0),(Slot::Particles,2048.0),(Slot::PhysicsDetail,0.7),(Slot::Lod,4.0),(Slot::Avatars,16.0),(Slot::Bandwidth,1500.0),(Slot::TagsOffset,-2.0)]{slot.set(&mut s,value);assert!((slot.get(&s)-value).abs()<1e-5);}Slot::TagsOffset.set(&mut s,100.0);assert_eq!(s.twilight_name_tag_offset,5);Slot::Lod.set(&mut s,100.0);assert_eq!(s.lod_factor,4.0);Slot::Particles.set(&mut s,-100.0);assert_eq!(s.max_particles,0);Slot::Bandwidth.set(&mut s,9999.0);assert_eq!(s.bandwidth_kbps,3000);}
#[test]fn name_tag_modes_keep_the_users_own_tag_choice(){for own in [false,true]{let mut s=Settings{show_own_name_tag:own,..Default::default()};NameTags::Brief.apply(&mut s);assert_eq!(NameTags::of(&s),NameTags::Brief);assert_eq!(s.show_own_name_tag,own);NameTags::Off.apply(&mut s);assert!(!s.show_friend_name_tags&&!s.show_other_name_tags);assert_eq!(s.show_own_name_tag,own);}}
