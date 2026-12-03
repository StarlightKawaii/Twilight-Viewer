#![allow(dead_code)]
use std::collections::BTreeSet;
include!(env!("TWILIGHT_PHOTO_VALUES"));
#[derive(Clone)]struct Settings{values:Values,shadows:bool}
impl std::ops::Deref for Settings{type Target=Values;fn deref(&self)->&Values{&self.values}}
impl std::ops::DerefMut for Settings{fn deref_mut(&mut self)->&mut Values{&mut self.values}}
impl Values{fn read(s:&Settings)->Self{s.values}fn write(&self,s:&mut Settings){s.values=*self;s.shadows=self.shadow_quality>0;}}
mod graphics_safety{pub fn sanitize_photo(s:&mut super::Settings){s.shadow_quality=s.shadow_quality.min(3);s.antialiasing=s.antialiasing.min(3);s.max_avatars=s.max_avatars.min(32);}}
fn boosted(mut v:Values)->Values{v.shadow_quality=4;v.antialiasing=4;v.max_avatars=100;v.draw_distance=512.0;v}
include!(env!("TWILIGHT_PHOTO_HELD"));
#[test]fn safety_limited_boost_and_retargets_restore_original_settings(){
    let mut s=Settings{values:Values{draw_distance:96.0,shadow_quality:1,antialiasing:1,max_avatars:12,..Default::default()},shadows:false};
    let original=s.values;let mut held=boost(&mut s);
    // The frame's normal guard runs too, as in the actual application.
    graphics_safety::sanitize_photo(&mut s);assert_eq!(s.shadow_quality,3);assert_eq!(s.max_avatars,32);
    held.sync(&s);held.restore(&mut s);assert_eq!(s.values,original);assert!(!s.shadows);
    let mut held=boost(&mut s);let mut step=held.user();step.shadow_quality=4;step.antialiasing=4;step.max_avatars=100;
    held.retarget(&mut s,step);graphics_safety::sanitize_photo(&mut s);held.sync(&s);held.restore(&mut s);assert_eq!(s.values,original);assert!(!s.shadows);
}
#[test]fn a_real_manual_edit_survives_turning_photo_quality_off(){
    let mut s=Settings{values:Values{shadow_quality:1,antialiasing:1,..Default::default()},shadows:false};let mut held=boost(&mut s);
    s.shadow_quality=2;held.sync(&s);held.restore(&mut s);assert_eq!(s.shadow_quality,2);assert_eq!(s.antialiasing,1);
}
