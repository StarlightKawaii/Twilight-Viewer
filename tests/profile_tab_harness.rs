//! Run the actual workspace routing with egui; the drawing shell is inert.
#![allow(dead_code)]
mod theme {pub struct Palette {pub violet_pale:egui::Color32}}
mod layout {pub fn work_area(ctx:&egui::Context)->egui::Rect{ctx.content_rect()}}
mod surface_opacity {
    pub fn window(_: &egui::Context,_:&str,_:bool)->f32{1.0}
    pub fn fade_after<T>(_: &egui::Context,_:egui::LayerId,_:T,_:&crate::theme::Palette,_:f32){}
}
mod twilight_fae {
    pub fn surface(_: &crate::theme::Palette)->egui::Frame{egui::Frame::new()}
    pub fn button(ui:&mut egui::Ui,_:&crate::theme::Palette,label:&str,size:egui::Vec2,_:bool)->egui::Response{ui.add_sized(size,egui::Button::new(label))}
    pub fn border_with_opacity(_: &egui::Context,_:egui::LayerId,_:egui::Rect,_:f32){}
}
mod twilight_art {pub fn header(_: &mut egui::Ui){}}
#[path="../overlay/twilight_screen.rs"] mod twilight_screen;
#[path="../overlay/workspace_layout.rs"] mod twilight_workspace_layout;

#[cfg(test)] mod grouped_workspaces {
    use super::*;
    use twilight_workspace_layout as layout;
    #[test] fn legacy_commands_reach_shared_tabs_and_selection_changes_only_once() {
        assert_eq!(layout::normalized(3),Some(2));assert_eq!(layout::normalized(4),Some(1));assert_eq!(layout::normalized(5),Some(2));assert_eq!(layout::normalized(6),Some(6));
        let ctx=egui::Context::default();twilight_screen::publish(&ctx,true,Some(2));
        let person=layout::Detail::Person(uuid::Uuid::from_u128(7));
        assert!(layout::select(&ctx,person,1));assert!(!layout::select(&ctx,person,1));assert!(layout::select(&ctx,person,2));
        layout::set_group_mode(&ctx,false);assert_eq!(layout::target(&ctx),Some(person));
        layout::set_group_mode(&ctx,true);assert_eq!(layout::target(&ctx),None);
        let group=layout::Detail::Group(uuid::Uuid::from_u128(8));layout::select(&ctx,group,3);layout::set_group_mode(&ctx,true);assert_eq!(layout::target(&ctx),Some(group));
        layout::set_group_mode(&ctx,false);assert_eq!(layout::target(&ctx),None);
    }
    fn palette()->theme::Palette {theme::Palette{violet_pale:egui::Color32::WHITE}}
    #[test] fn places_before_map_both_render_in_one_window_without_overlap() {
        let ctx=egui::Context::default();let p=palette();
        for _ in 0..3 {
            twilight_screen::publish(&ctx,true,Some(1));layout::map_panels(&ctx,true);
            let(mut a,mut b)=(None,None);
            let _=ctx.run_ui(egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1440.0,1000.0))),..Default::default()},|ui|{
                let mut open=true;
                twilight_screen::show(ui.ctx(),&p,&mut open,"places",|ui|{a=Some(ui.max_rect());ui.label("Native Places");});
                twilight_screen::show(ui.ctx(),&p,&mut open,"worldmap",|ui|{b=Some(ui.max_rect());ui.label("Native Map");});
            });
            let(a,b)=(a.expect("places body"),b.expect("map body"));assert!(b.right()<=a.left());assert!(a.height()>100.0 && b.height()>100.0);
        }
    }
    #[test] fn selected_profile_uses_right_pane_and_other_profiles_stay_hidden() {
        let ctx=egui::Context::default();let p=palette();let id=uuid::Uuid::from_u128(123);let other=uuid::Uuid::from_u128(124);
        twilight_screen::publish(&ctx,true,Some(2));layout::select(&ctx,layout::Detail::Person(other),1);layout::select(&ctx,layout::Detail::Person(id),2);
        assert!(twilight_screen::profile_hidden(&ctx,&format!("profile-{other}")));
        let(mut list,mut detail)=(None,None);
        let _=ctx.run_ui(egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1440.0,1000.0))),..Default::default()},|ui|{
            let mut open=true;
            twilight_screen::show(ui.ctx(),&p,&mut open,"people",|ui|{assert!(layout::people(ui.ctx()));list=layout::split_people(ui).0;});
            assert!(!layout::people(ui.ctx()));
            twilight_screen::show(ui.ctx(),&p,&mut open,&format!("profile-{id}"),|ui|detail=Some(ui.max_rect()));
        });
        assert!(list.unwrap().right()<detail.unwrap().left());
        twilight_screen::publish(&ctx,true,Some(0));assert!(twilight_screen::profile_hidden(&ctx,&format!("profile-{id}")));
    }
}
mod group_profile {pub fn request_open(ctx:&egui::Context,id:uuid::Uuid){ctx.data_mut(|d|{let key=egui::Id::unique("requested-group-test");let mut ids=d.get_temp::<Vec<uuid::Uuid>>(key).unwrap_or_default();ids.push(id);d.insert_temp(key,ids);});}}
#[cfg(test)]mod native_people_selection {
    use uuid::Uuid;
    struct Friend{id:Uuid}struct Social{friends:Vec<Friend>}struct World{agent_id:Uuid,social:Social}
    struct PeopleUi{sheet:Option<Uuid>,sheet_group:bool,twilight_sheet_serial:u64}
    #[derive(Debug,PartialEq)]enum PeopleAction{Profile(Uuid),RosterProfile(Uuid)}
    include!(env!("TWILIGHT_PEOPLE_DETAIL"));
    #[test]fn switching_person_and_group_lists_does_not_reopen_a_stale_sheet(){
        let ctx=egui::Context::default();super::twilight_screen::publish(&ctx,true,Some(2));
        let world=World{agent_id:Uuid::from_u128(1),social:Social{friends:vec![Friend{id:Uuid::from_u128(2)}]}};
        let mut st=PeopleUi{sheet:Some(Uuid::from_u128(2)),sheet_group:false,twilight_sheet_serial:1};let mut actions=Vec::new();
        super::twilight_workspace_layout::set_group_mode(&ctx,true);twilight_detail(&ctx,&world,&st,&mut actions);
        assert!(actions.is_empty());assert_eq!(super::twilight_workspace_layout::target(&ctx),None);
        st.sheet_group=true;st.sheet=Some(Uuid::from_u128(3));st.twilight_sheet_serial+=1;twilight_detail(&ctx,&world,&st,&mut actions);twilight_detail(&ctx,&world,&st,&mut actions);
        assert_eq!(ctx.data(|d|d.get_temp::<Vec<Uuid>>(egui::Id::unique("requested-group-test"))).unwrap(),vec![Uuid::from_u128(3)]);
        super::twilight_workspace_layout::set_group_mode(&ctx,false);twilight_detail(&ctx,&world,&st,&mut actions);assert!(actions.is_empty());assert_eq!(super::twilight_workspace_layout::target(&ctx),None);
        st.sheet_group=false;st.sheet=Some(Uuid::from_u128(2));st.twilight_sheet_serial+=1;twilight_detail(&ctx,&world,&st,&mut actions);assert_eq!(actions.pop(),Some(PeopleAction::RosterProfile(Uuid::from_u128(2))));
        st.sheet=Some(Uuid::from_u128(4));st.twilight_sheet_serial+=1;twilight_detail(&ctx,&world,&st,&mut actions);assert_eq!(actions.pop(),Some(PeopleAction::Profile(Uuid::from_u128(4))));
    }
}


mod graphics_safety {
    static SAFE:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(true);
    pub struct Limits {pub photo_boost:bool}
    pub fn current()->Limits {Limits{photo_boost:SAFE.load(std::sync::atomic::Ordering::Relaxed)}}
    pub fn set(value:bool){SAFE.store(value,std::sync::atomic::Ordering::Relaxed);}
}
mod widgets {pub fn switch(ui:&mut egui::Ui,_:&crate::theme::Palette,on:&mut bool)->egui::Response{ui.checkbox(on,"")}}
#[path="../overlay/workflow_controls.rs"] mod twilight_workflow_controls;

#[cfg(test)] mod stable_workspace_checks {
    use super::*;
    #[test]fn content_and_tabs_do_not_resize_workspace() {
        let ctx=egui::Context::default();let p=theme::Palette{violet_pale:egui::Color32::WHITE};
        let mut stable=None;
        for i in 0..16 {
            twilight_screen::publish(&ctx,true,Some(if i%2==0{0}else{6}));
            let output=ctx.run_ui(egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1440.0,1000.0))),..Default::default()},|ui|{
                let mut open=true;
                twilight_screen::show(ui.ctx(),&p,&mut open,if i%2==0{"inventory"}else{"appearance"},|ui|{
                    // Content that formerly forced egui to grow to the whole screen.
                    ui.label("A long inventory name ".repeat(if i%3==0{100}else{1}));
                    ui.allocate_space(egui::vec2(if i%3==0{2800.0}else{200.0},if i%2==0{1800.0}else{100.0}));
                });
            });
            assert!(!output.shapes.is_empty());
            let size=egui::AreaState::load(&ctx,egui::Id::unique("twilight-workspace")).unwrap().size.unwrap();
            if i>2 {if let Some(before)=stable {assert!((size-before).length()<1.0,"workspace changed from {before:?} to {size:?}");} stable=Some(size);}
        }
    }
    #[test]fn inventory_appearance_only_claims_its_selected_side_tab(){
        let ctx=egui::Context::default();let p=theme::Palette{violet_pale:egui::Color32::WHITE};
        let mut placed=None;
        for _ in 0..3 {
            twilight_screen::publish(&ctx,true,Some(0));
            let _=ctx.run_ui(egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1440.0,1000.0))),..Default::default()},|ui|{
                let mut open=true;
                twilight_screen::show(ui.ctx(),&p,&mut open,"inventory",|ui|{assert!(!twilight_workspace_layout::inventory_tabs(ui,&p));twilight_workspace_layout::inventory_slot(ui);});
                assert!(twilight_workspace_layout::inventory_appearance(ui.ctx()));
                assert!(twilight_workspace_layout::secondary(ui.ctx(),"appearance"));
                twilight_screen::show(ui.ctx(),&p,&mut open,"appearance",|ui|placed=Some(ui.max_rect()));
            });
        }
        assert!(placed.unwrap().height()>200.0);
        ctx.data_mut(|d|d.insert_persisted(egui::Id::unique("twilight-inventory-preview-tab"),true));
        assert!(!twilight_workspace_layout::secondary(&ctx,"appearance"));
        twilight_screen::publish(&ctx,true,Some(2));assert!(!twilight_workspace_layout::inventory_appearance(&ctx));
    }
}

#[cfg(test)] mod embedded_item_checks {
    use super::*;
    #[test]fn native_item_viewers_dock_by_exact_item_and_keep_inactive_editors(){
        let ctx=egui::Context::default();twilight_screen::publish(&ctx,true,Some(0));
        let first=uuid::Uuid::from_u128(51);let other=uuid::Uuid::from_u128(52);let editor=uuid::Uuid::from_u128(53);
        twilight_workspace_layout::preview_item(&ctx,first);
        let ids=[format!("notecard_preview_{editor}_{first}"),format!("inventory_preview_{editor}_{first}"),format!("script_editor_{}_{first}",uuid::Uuid::nil()),format!("gesture_{first}")];
        for id in &ids {assert_eq!(twilight_workspace_layout::native_item(id),Some(first));assert_eq!(twilight_workspace_layout::item_dock(&ctx,id),Some(false));}
        assert_eq!(twilight_workspace_layout::native_item(&format!("script_editor_{editor}_{first}")),None,"task scripts are independent");
        assert_eq!(twilight_workspace_layout::native_item(&format!("script_editor_{}_{first}_close",uuid::Uuid::nil())),None,"save/discard confirmations are ordinary modals");
        let mut drawn=None;
        let _=ctx.run_ui(egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1200.0,800.0))),..Default::default()},|ui|{
            twilight_workspace_layout::item_slot(ui,Some(first));
            for id in &ids{assert_eq!(twilight_workspace_layout::item_dock(ui.ctx(),id),Some(true));}
            twilight_workspace_layout::show_item(ui.ctx(),&ids[0],|ui|{assert_eq!(ui.layer_id(),egui::LayerId::new(egui::Order::Middle,egui::Id::unique(&ids[0])),"native edit/find shortcuts retain their real window identity");drawn=Some(ui.max_rect());});
        });assert!(drawn.unwrap().width()>300.0);
        twilight_workspace_layout::preview_item(&ctx,other);
        assert_eq!(twilight_workspace_layout::item_dock(&ctx,&ids[0]),Some(false));
        twilight_screen::publish(&ctx,true,Some(2));assert_eq!(twilight_workspace_layout::item_dock(&ctx,&ids[0]),Some(false));
        twilight_screen::publish(&ctx,false,None);assert_eq!(twilight_workspace_layout::item_dock(&ctx,&ids[0]),None,"turning the workspace off restores ordinary windows");
    }
}
#[cfg(test)]mod appearance_host_selection {
    use super::*;
    #[test]fn outfits_main_tab_and_inventory_avatar_keep_separate_bodies(){
        let ctx=egui::Context::default();
        assert_eq!(twilight_screen::TABS[6],"Outfits");
        twilight_screen::publish(&ctx,true,Some(6));
        assert!(!twilight_workspace_layout::appearance_preview(&ctx,false));
        assert!(!twilight_workspace_layout::appearance_preview(&ctx,true));
        twilight_screen::publish(&ctx,true,Some(0));
        ctx.data_mut(|d|d.insert_persisted(egui::Id::unique("twilight-inventory-preview-tab"),false));
        let _=ctx.run_ui(Default::default(),|ui|twilight_workspace_layout::inventory_slot(ui));
        assert!(twilight_workspace_layout::appearance_preview(&ctx,true),"opening Outfits must never replace Inventory’s avatar pane");
        twilight_screen::publish(&ctx,false,None);
        assert!(twilight_workspace_layout::appearance_preview(&ctx,false));
        assert!(!twilight_workspace_layout::appearance_preview(&ctx,true));
    }
    #[test]fn stale_inventory_and_map_floaters_cannot_replace_the_active_appearance_body(){
        let ctx=egui::Context::default();let p=theme::Palette{violet_pale:egui::Color32::WHITE};
        for _ in 0..4 {
            twilight_screen::publish(&ctx,true,Some(6));let(mut stale,mut appearance)=(0,0);
            let _=ctx.run_ui(egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(1440.0,1000.0))),..Default::default()},|ui|{
                let mut open=true;
                for id in ["inventory","worldmap","places","people"]{assert!(twilight_screen::show(ui.ctx(),&p,&mut open,id,|_|stale+=1).is_none());}
                twilight_screen::show(ui.ctx(),&p,&mut open,"appearance",|ui|{appearance+=1;ui.label("Real appearance body");});
            });assert_eq!(stale,0);assert_eq!(appearance,1);
        }
    }
}
