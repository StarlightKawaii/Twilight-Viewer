//! Twilight's original workflow menus. Existing action handlers keep permissions.
use super::*;
use crate::twilight_navigation::{Group, GROUPS};

fn action(ui: &mut egui::Ui, p: &Palette, cmd: &'static str, panels: &mut Panels, out: &mut BarAction) {
    if menu::command(ui,p,cmd) { *out=super::run_command(ui.ctx(),cmd,panels); }
}
fn item(ui: &mut egui::Ui, p: &Palette, icon: &str, label: &str, keys: &str) -> bool {
    menu::item_keys(ui,p,icon,label,keys)
}
pub(super) fn toolbar(ui: &mut egui::Ui,p: &Palette,panels: &mut Panels,st: &StatusInfo,out: &mut BarAction) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x=8.0;
        for group in GROUPS {
            menu::button(ui,p,egui::Button::new(egui::RichText::new(group.label()).size(14.0)).min_size(Vec2::new(84.0,32.0)),|ui| {
                menu::searchable(ui,p,|ui| body(ui,p,panels,st,out,group));
            });
        }
        if ui.add_sized([100.0,32.0],egui::Button::new("Quick Prefs")).clicked() {*out=BarAction::TwilightQuick;}
        crate::ui::twilight_art::corner(ui);
    });
}
pub(super) fn tree(ui: &mut egui::Ui,p: &Palette,panels: &mut Panels,st: &StatusInfo,out: &mut BarAction) {
    for group in GROUPS {
        menu::submenu(ui,p,"moon-stars",group.label(),true,|ui| body(ui,p,panels,st,out,group));
    }
}
fn body(ui: &mut egui::Ui,p: &Palette,panels: &mut Panels,st: &StatusInfo,out: &mut BarAction,group: Group) {
    ui.set_min_width(270.0);
    match group {
        Group::Explore => {
            if item(ui,p,"map-2","World map and favorite places","M") { *out=super::run_command(ui.ctx(),"worldmap",panels); }
            action(ui,p,"places",panels,out);
            action(ui,p,"minimap",panels,out);
            if item(ui,p,"eye","First / third person","V") { *out=BarAction::ToggleMouselook; }
            action(ui,p,"move",panels,out);
            action(ui,p,"search",panels,out);
            menu::separator(ui,p);
            if menu::item_if(ui,p,"home-filled","Go home",st.home_entry) { *out=BarAction::TeleportHome; }
            if item(ui,p,"history","Recent places","") { *out=BarAction::TeleportHistory; }
        }
        Group::Create => {
            if item(ui,p,"folder","Inventory","I") { *out=super::run_command(ui.ctx(),"inventory",panels); }
            if item(ui,p,"tools","Build and edit","B") { *out=BarAction::Build(0); }
            if item(ui,p,"cube","Preview mesh, textures and materials","") { *out=BarAction::TwilightAssets; }
            if item(ui,p,"file-import","Import scripts in bulk","") { *out=BarAction::TwilightScripts; }
            action(ui,p,"import",panels,out);
            action(ui,p,"texture_library",panels,out);
            action(ui,p,"appearance",panels,out);
            menu::submenu(ui,p,"tools","More creation tools",true,|ui| {
                for cmd in ["build_create","build_land","edit_particles","blender_live","pose_stand","avatar_studio"] { action(ui,p,cmd,panels,out); }
            });
        }
        Group::Photo => {
            if item(ui,p,"camera","Open photo studio","P") { *out=BarAction::PhotoWindow; }
            action(ui,p,"photo_roll",panels,out);
            action(ui,p,"phototools",panels,out);
            action(ui,p,"myenvironments",panels,out);
            action(ui,p,"pose_stand",panels,out);
            if item(ui,p,"sparkles","Fae rez effects","") { *out=BarAction::TwilightSettings(super::super::options::Page::Fun,0); }
            menu::submenu(ui,p,"camera-plus","More photo tools",true,|ui| {
                for cmd in ["360capture","snapshot_to_disk","second_camera","director"] { action(ui,p,cmd,panels,out); }
                if menu::check(ui,p,"camera-off","Quiet shutter",st.quiet_snapshots,true) { *out=BarAction::ToggleQuietSnapshots; }
            });
        }
        Group::Connect => {
            if item(ui,p,"messages","Chat","Enter") { *out=BarAction::TwilightChat; }
            action(ui,p,"people",panels,out);
            action(ui,p,"friends",panels,out);
            if item(ui,p,"users-group","Groups","") { panels.people=true; panels.people_tab=2; }
            if item(ui,p,"headset","Voice controls","") { *out=super::run_command(ui.ctx(),"voice",panels); }
            action(ui,p,"gestures",panels,out);
            if item(ui,p,"bell","Notifications","") { *out=BarAction::TwilightSettings(super::super::options::Page::Chat,1); }
        }
        Group::Twilight => {
            if item(ui,p,"settings","Settings","") { *out=BarAction::TwilightSettings(super::super::options::Page::Layout,0); }
            if item(ui,p,"typography","Text and readability","") { *out=BarAction::TwilightSettings(super::super::options::Page::Accessibility,0); }
            if item(ui,p,"keyboard","Keyboard and mouse","") { *out=BarAction::TwilightSettings(super::super::options::Page::Controls,0); }
            action(ui,p,"huds",panels,out);
            menu::submenu(ui,p,"help-circle","Help and information",true,|ui| {
                if item(ui,p,"keyboard","Keyboard shortcuts","") { *out=BarAction::TwilightSettings(super::super::options::Page::Shortcuts,0); }
                if item(ui,p,"info-circle","About Twilight Viewer","") { panels.about=true; }
                if item(ui,p,"flag","Report abuse","") { *out=BarAction::ReportAbuse; }
                action(ui,p,"gridstatus",panels,out);
            });
            menu::submenu(ui,p,"adjustments","Advanced tools",true,|ui| {
                for cmd in ["performance","settings_debug","areasearch","soundexplorer","assetblacklist","experiences","money_tracker"] { action(ui,p,cmd,panels,out); }
                if menu::item_if(ui,p,"keyboard","Release scripted controls",st.release_keys) { *out=BarAction::ReleaseKeys; }
            });
            menu::separator(ui,p);
            if item(ui,p,"logout","Log out","") { *out=BarAction::Logout; }
            if item(ui,p,"power","Quit Twilight Viewer","") { *out=BarAction::Quit; }
        }
    }
}
