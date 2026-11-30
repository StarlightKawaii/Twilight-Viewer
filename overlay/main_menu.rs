//! Esc opens this system menu. The world and network keep running.
use super::*;
impl App {
    pub(super) fn show_twilight_main_menu(&mut self,ctx:&egui::Context,p:&crate::theme::Palette) {
        if !self.in_world() || !self.twilight_input.main_menu {return;}
        let mut chosen=0;
        egui::Modal::new(egui::Id::unique("twilight-main-menu"))
            .frame(egui::Frame::new().fill(p.panel).stroke(egui::Stroke::new(1.0,p.violet_light)).inner_margin(22))
            .show(ctx,|ui| {
                ui.set_width(330.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Twilight").size(26.0).color(p.violet_pale));
                    ui::twilight_art::header(ui);
                });
                ui.label(egui::RichText::new("Main Menu").size(15.0).color(p.muted));
                ui.add_space(12.0);
                for (code,label) in [(1,"Return to world"),(2,"Settings"),(3,"Keyboard and mouse"),(4,"About Twilight Viewer"),(5,"Log out"),(6,"Quit viewer")] {
                    if ui.add_sized([330.0,38.0],egui::Button::new(label)).clicked() {chosen=code;}
                    ui.add_space(5.0);
                }
                ui.add_space(6.0);
                ui.small("Esc · Main Menu     Hold Alt · Free mouse");
            });
        if chosen==0 {return;}
        self.twilight_input.main_menu=false;
        match chosen {
            1=>{},
            2|3=>{
                self.twilight_input.settings_from_menu=true;
                self.options_ui.open(if chosen==2 {ui::options::Page::Layout} else {ui::options::Page::Controls},0);
                self.panels.settings=true;
            },
            4=>self.panels.about=true,
            5=>{
                self.ik_editor.stop_editing(); self.want_scene_capture=true; self.release_bridge();
                self.net.send(NetCommand::Logout); self.world.system_message(aurora_i18n::tr!("app-logging-out"));
            },
            6=>self.request_exit(),
            _=>{}
        }
    }
    pub(super) fn twilight_select_screen(&mut self,tab:Option<u8>) {
        self.twilight_input.workspace=tab;
        self.panels.inventory=tab==Some(0);
        self.panels.world_map=tab==Some(1);
        self.panels.people=matches!(tab,Some(2|3));
        self.panels.places=tab==Some(4);
        self.panels.appearance=tab==Some(5);
        if tab==Some(2) {self.panels.people_tab=ui::people::TAB_FRIENDS;}
        if tab==Some(3) {self.panels.people_tab=ui::people::TAB_GROUPS;}
    }
    pub(super) fn twilight_workspace_frame(&mut self) {
        let enabled=self.settings.twilight_mmo_interface && self.in_world();
        if !enabled {ui::twilight_screen::publish(&self.egui_ctx,false,None);return;}
        if let Some(request)=ui::twilight_screen::take_request(&self.egui_ctx) {
            if request==255 {self.twilight_select_screen(None);}
            else if request<=5 {
                let permitted=match request {0=>!self.rlva_refuses_shortcut(Action::Inventory),1=>!self.rlva_refuses_shortcut(Action::WorldMap),_=>true};
                if permitted {self.twilight_select_screen(Some(request));}
            }
        }
        let panels=[self.panels.inventory,self.panels.world_map,self.panels.people && self.panels.people_tab!=ui::people::TAB_GROUPS,self.panels.people && self.panels.people_tab==ui::people::TAB_GROUPS,self.panels.places,self.panels.appearance];
        let current=self.twilight_input.workspace;
        let newly_open=panels.iter().enumerate().find(|(i,on)|**on && Some(*i as u8)!=current).map(|(i,_)|i as u8);
        if let Some(tab)=newly_open {self.twilight_select_screen(Some(tab));}
        else if current.is_some_and(|i|!panels[usize::from(i)]) {self.twilight_select_screen(None);}
        ui::twilight_screen::publish(&self.egui_ctx,true,self.twilight_input.workspace);
        if self.twilight_input.settings_from_menu && !self.panels.settings {
            self.twilight_input.settings_from_menu=false;
            self.twilight_input.main_menu=true;
        }
    }
}
