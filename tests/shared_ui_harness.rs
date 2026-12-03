//! Real settings migration and Enter handoff; no grid, OS input or rendering.
#![allow(dead_code)]
#[path="../overlay/chat_focus.rs"]mod chat_focus;
#[derive(Clone)]struct Settings{
    disable_glass:bool,twilight_transparent_ui:bool,twilight_transparency_migrated:bool,
    conversations_opacity:f32,window_opacity_active:f32,window_opacity_inactive:f32,menu_opacity:f32,bar_opacity:f32,pie_opacity:f32,pie_opacity_override:bool,
}
include!(env!("TWILIGHT_OPACITY_MIGRATION"));
impl Settings{include_migration!();}
mod disable_glass{pub fn demo_override()->Option<bool>{None}}
include!(env!("TWILIGHT_WANTED_GLASS"));
fn settings()->Settings{Settings{disable_glass:false,twilight_transparent_ui:true,twilight_transparency_migrated:false,conversations_opacity:0.42,window_opacity_active:1.0,window_opacity_inactive:1.0,menu_opacity:1.0,bar_opacity:1.0,pie_opacity:0.85,pie_opacity_override:false}}
#[test]fn menus_and_windows_get_chat_opacity_once_and_master_off_keeps_saved_values(){let mut s=settings();assert!(s.migrate_shared_transparency());assert_eq!([s.window_opacity_active,s.window_opacity_inactive,s.menu_opacity,s.bar_opacity,s.pie_opacity],[0.42;5]);assert!(s.pie_opacity_override);assert!(!wanted_disable_glass(&s));let saved=[s.window_opacity_active,s.menu_opacity,s.conversations_opacity];s.twilight_transparent_ui=false;assert!(wanted_disable_glass(&s));s.twilight_transparent_ui=true;assert!(!wanted_disable_glass(&s));assert_eq!(saved,[s.window_opacity_active,s.menu_opacity,s.conversations_opacity]);s.menu_opacity=0.8;assert!(!s.migrate_shared_transparency());assert_eq!(s.menu_opacity,0.8);s.disable_glass=true;assert!(wanted_disable_glass(&s),"accessibility override stays authoritative");}
#[test]fn invalid_chat_opacity_does_not_seed_invalid_backgrounds(){let mut s=settings();s.conversations_opacity=f32::NAN;s.migrate_shared_transparency();assert_eq!(s.window_opacity_active,0.62);}
fn focused(ctx:&egui::Context)->egui::Id {let id=egui::Id::unique("actual-chat-field");let _=ctx.run_ui(Default::default(),|ui|{ui.text_edit_singleline(&mut String::new());});ctx.memory_mut(|m|m.request_focus(id));id}
#[test]fn enter_returns_world_control_with_chat_visible_and_send_button_keeps_focus(){let ctx=egui::Context::default();let id=focused(&ctx);assert!(chat_focus::typing(true,true,true));assert!(chat_focus::return_after_enter(&ctx,true,false));assert_eq!(ctx.memory(|m|m.focused()),None);assert!(chat_focus::take_return(&ctx));assert!(!chat_focus::take_return(&ctx));let chat_open=true;assert!(!chat_focus::typing(chat_open,false,false));assert!(chat_open,"chat remains visible");ctx.memory_mut(|m|m.request_focus(id));assert!(!chat_focus::return_after_enter(&ctx,true,true));assert_eq!(ctx.memory(|m|m.focused()),Some(id));assert!(!chat_focus::take_return(&ctx));assert!(!chat_focus::return_after_enter(&ctx,false,false));assert!(chat_focus::typing(true,false,true),"clicking into chat resumes typing");}
