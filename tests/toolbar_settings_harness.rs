//! Production migration over saved toolbar data; no preference files touched.
#![allow(dead_code)]
#[derive(Clone,Debug,PartialEq,Eq)]struct ToolButton{icon:String,command:String,tooltip:String}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum ButtonMode{IconsOnly,IconsWithText,TextOnly}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Align{Start,Center,End}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Sizing{Auto,Fixed,Fill}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]struct BarStyle{mode:Option<ButtonMode>,align:Option<Align>,sizing:Option<Sizing>}
#[derive(Default)]struct ToolbarSettings{twilight_toolbar_migrated:bool,bottom_style:BarStyle,buttons:Option<Vec<ToolButton>>}
include!(env!("TWILIGHT_TOOLBAR_MIGRATION"));
impl ToolbarSettings{migrate_toolbar!();}
fn button(command:&str)->ToolButton{ToolButton{command:command.into(),icon:command.into(),tooltip:command.into()}}
#[test]fn old_saved_text_buttons_gain_icons_centering_and_appearance_beside_inventory(){
    let mut s=ToolbarSettings{buttons:Some(vec![button("conversations"),button("inventory"),button("worldmap"),button("appearance")]),bottom_style:BarStyle{mode:Some(ButtonMode::TextOnly),align:Some(Align::Start),sizing:Some(Sizing::Fill)},..Default::default()};
    assert!(s.migrate_twilight_toolbar());assert_eq!(s.bottom_style.mode,Some(ButtonMode::IconsWithText));assert_eq!(s.bottom_style.align,Some(Align::Center));assert_eq!(s.bottom_style.sizing,Some(Sizing::Auto));
    let commands:Vec<_>=s.buttons.as_ref().unwrap().iter().map(|b|b.command.as_str()).collect();assert_eq!(commands,vec!["conversations","inventory","appearance","worldmap"]);
    s.buttons.as_mut().unwrap().retain(|b|b.command!="appearance");s.bottom_style.mode=Some(ButtonMode::TextOnly);assert!(!s.migrate_twilight_toolbar());assert_eq!(s.bottom_style.mode,Some(ButtonMode::TextOnly));assert!(!s.buttons.unwrap().iter().any(|b|b.command=="appearance"));
}
#[test]fn intentionally_empty_toolbar_stays_empty_and_other_commands_are_kept(){
    let mut s=ToolbarSettings{buttons:Some(vec![]),..Default::default()};assert!(s.migrate_twilight_toolbar());assert!(s.buttons.unwrap().is_empty());
    let mut s=ToolbarSettings{buttons:Some(vec![button("inventory"),button("special_custom_command")]),..Default::default()};assert!(s.migrate_twilight_toolbar());let v=s.buttons.unwrap();assert_eq!(v[1].command,"appearance");assert_eq!(v[2].command,"special_custom_command");
}
