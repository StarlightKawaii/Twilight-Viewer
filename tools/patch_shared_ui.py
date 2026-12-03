"""Shared transparency, Enter handoff and native Firestorm-style quick prefs."""
from patch_workspace_inventory import function
import json

def apply(root,read,write,edit):
    b='crates/aurora-viewer/src/'
    # Preserve the native Appearance action and saved command token; its main
    # workspace page now opens My Outfits, while Inventory keeps its avatar.
    p=b+'ui/appearance.rs'
    edit(p,'''        if !st.twilight_list_mode {
            if crate::ui::twilight_equipment::draw(ui,p) {st.twilight_list_mode=true;}
            return;
        }
        if ui.button("Back to avatar preview").clicked() {st.twilight_list_mode=false;}''','''        if super::twilight_workspace_layout::appearance_preview(ctx,st.twilight_list_mode) {
            if crate::ui::twilight_equipment::draw(ui,p) {
                st.twilight_list_mode=true;
                if super::twilight_screen::enabled(ctx) {
                    ctx.data_mut(|d|d.insert_temp(egui::Id::unique("twilight-open-outfits"),true));
                }
            }
            return;
        }
        if !super::twilight_screen::enabled(ctx) && ui.button(aurora_i18n::tr!("twilight-back-avatar-preview")).clicked() {st.twilight_list_mode=false;}''')
    edit(p,'fn twilight_open_outfits(&mut self) {self.twilight_list_mode=true;}','fn twilight_open_outfits(&mut self) {self.twilight_list_mode=true;self.tab=1;self.editing=false;self.adding=false;}')
    p=b+'app/twilight_menu.rs'
    edit(p,'if request == 6 { self.appearance_ui.twilight_open_preview(); }','if request == 6 { self.appearance_ui.twilight_open_outfits(); }')
    edit(p,'        self.twilight_input.workspace = tab;','''        if tab==Some(6) && self.twilight_input.workspace!=Some(6) {
            self.appearance_ui.twilight_open_outfits();
        }
        self.twilight_input.workspace = tab;''')
    write(b+'ui/twilight_chat_focus.rs',(root/'overlay/chat_focus.rs').read_text())
    edit(b+'ui/mod.rs','pub(crate) mod twilight_workflow_controls;','pub(crate) mod twilight_workflow_controls;\npub(crate) mod twilight_chat_focus;')
    p=b+'settings.rs'
    edit(p,'    pub window_opacity_active: f32,','''    pub window_opacity_active: f32,
    pub twilight_transparent_ui: bool,
    #[serde(default)]
    pub twilight_transparency_migrated: bool,
    pub twilight_name_tag_offset: i32,''')
    edit(p,'        self.name_tag_distance = self.name_tag_distance.clamp(0.0, 128.0);','        self.name_tag_distance = self.name_tag_distance.clamp(0.0, 128.0);\n        self.twilight_name_tag_offset=self.twilight_name_tag_offset.clamp(-5,5);')
    edit(p,'            window_opacity_active: 1.0,','''            window_opacity_active: 0.62,
            twilight_transparent_ui: true,
            twilight_transparency_migrated: true,
            twilight_name_tag_offset: 0,''')
    edit(p,'            window_opacity_inactive: 1.0,','            window_opacity_inactive: 0.62,')
    edit(p,'            bar_opacity: 1.0,','            bar_opacity: 0.62,')
    edit(p,'            menu_opacity: 1.0,','            menu_opacity: 0.62,')
    edit(p,'            pie_opacity_override: false,','            pie_opacity_override: true,')
    edit(p,'            pie_opacity: crate::ui::surface_opacity::PIE,','            pie_opacity: 0.62,')
    source=read(p);old=function(source,'    fn load_from(');new=old.rsplit('        s\n',1);assert len(new)==2
    edit(p,old,new[0]+'        s.migrate_shared_transparency();\n        s\n'+new[1])
    edit(p,'    pub fn migrate_toolbar(&mut self, account: uuid::Uuid) -> bool {','''    pub(crate) fn migrate_shared_transparency(&mut self)->bool {
        if self.twilight_transparency_migrated {return false;}
        let opacity=if self.conversations_opacity.is_finite(){self.conversations_opacity.clamp(0.0,1.0)}else{0.62};
        self.window_opacity_active=opacity;self.window_opacity_inactive=opacity;
        self.menu_opacity=opacity;self.bar_opacity=opacity;
        self.pie_opacity_override=true;self.pie_opacity=opacity;
        self.twilight_transparency_migrated=true;true
    }
    pub fn migrate_toolbar(&mut self, account: uuid::Uuid) -> bool {''')
    p=b+'app.rs'
    edit(p,'    settings.disable_glass\n}','    settings.disable_glass || !settings.twilight_transparent_ui\n}')
    edit(p,'    fn frame(&mut self, event_loop: &ActiveEventLoop) {\n        self.twilight_graphics_guard();','''    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        self.twilight_graphics_guard();
        self.scene.twilight_name_tag_offset=self.settings.twilight_name_tag_offset.clamp(-5,5) as f32/10.0;''')
    # Native and Twilight entry points now open the same window.
    edit(p,'BarAction::TwilightQuick => {self.twilight_panel_pointer(); self.twilight_input.quick_prefs=!self.twilight_input.quick_prefs;}','BarAction::TwilightQuick => {self.twilight_panel_pointer(); ui::widgets::toggle_floater(&self.egui_ctx,ui::quick_prefs::WINDOW,&mut self.panels.quick_prefs);}')
    p=b+'ui/options/pages/twilight_transparency.rs'
    edit(p,'        cx.note(tr!("twilight-transparency-help"));','''        cx.toggle(tr!("twilight-transparent-ui"),tr!("twilight-transparent-ui-help"),&field!(twilight_transparent_ui));
        cx.note(tr!("twilight-transparency-help"));''')
    # A window looking like chat must also include Escape's own system menu.
    p=b+'app/twilight_menu.rs';s=read(p)
    s=s.replace('        let shown = egui::Modal::new','''        let opacity=ui::surface_opacity::menus();
        let mut frame=ui::twilight_fae::surface(p);
        frame.fill=frame.fill.gamma_multiply(opacity);frame.shadow.color=frame.shadow.color.gamma_multiply(opacity);
        let shown = egui::Modal::new''',1).replace('.frame(ui::twilight_fae::surface(p))','.frame(frame)',1)
    old=function(s,'    pub(super) fn show_twilight_quick_prefs(')
    new='''    pub(super) fn show_twilight_quick_prefs(&mut self,ctx:&egui::Context,_p:&crate::theme::Palette) {
        if self.in_world() && std::mem::take(&mut self.twilight_input.quick_prefs) {
            ui::widgets::open_floater(ctx,ui::quick_prefs::WINDOW,&mut self.panels.quick_prefs);
        }
    }'''
    s=s.replace(old,new,1);write(p,s)
    p=b+'ui/exit.rs'
    edit(p,'        let response = widgets::Modal::new(id).transparent_backdrop().frame(super::twilight_fae::surface(p)).show(ctx, |ui| {','''        let mut frame=super::twilight_fae::surface(p);
        let opacity=super::surface_opacity::menus();
        frame.fill=frame.fill.gamma_multiply(opacity);frame.shadow.color=frame.shadow.color.gamma_multiply(opacity);
        let response = widgets::Modal::new(id).transparent_backdrop().frame(frame).show(ctx, |ui| {''')
    # Enter's normal dispatch, history, channels, IM and IME handling stay native.
    for p in [b+'ui/chat.rs',b+'ui/chat/compose.rs']:
        s=read(p)
        if p.endswith('/compose.rs'):
            before='if returns_to_world(local, st.enter_toggles_in(local), st.keep_focus, sent, send_clicked) {'
        else:
            before='if compose::returns_to_world(local, st.enter_toggles_in(local), st.keep_focus, sent, send_clicked) {'
        after='''if crate::ui::twilight_chat_focus::return_after_enter(ui.ctx(),st.twilight_mmo,send_clicked) {
                    st.let_keyboard_go();st.emoji_open=false;st.gif_open=false;
                    resp.surrender_focus();
                } else '''+before
        if s.count(before)!=1:raise ValueError('chat send anchor '+p)
        write(p,s.replace(before,after,1))
    p=b+'app/twilight.rs';s=read(p)
    anchor='    pub(super) fn twilight_frame(&mut self) {'
    s=s.replace(anchor,anchor+'''
        if ui::twilight_chat_focus::take_return(&self.egui_ctx) && self.settings.twilight_mmo_interface {
            self.twilight_input.chat_requested=false;
            self.twilight_input.pointer_unlocked=false;
            self.chat_ui.let_keyboard_go();
        }''',1)
    s=s.replace('|| self.build.open || self.panels.chat || self.panels.inventory','|| self.build.open || ui::twilight_chat_focus::typing(self.panels.chat,self.twilight_input.chat_requested,self.egui_ctx.egui_wants_keyboard_input()) || self.panels.inventory',1)
    s=s.replace('self.twilight_input.main_menu || self.twilight_input.quick_prefs ||','self.twilight_input.main_menu || self.twilight_input.quick_prefs || self.panels.quick_prefs ||',1)
    s=s.replace('if self.twilight_input.quick_prefs {self.twilight_input.quick_prefs=false;return true;}','if self.twilight_input.quick_prefs || self.panels.quick_prefs {self.twilight_input.quick_prefs=false;self.panels.quick_prefs=false;return true;}',1)
    write(p,s)
    # Optional name-tag correction follows Ansariel's LLVOAvatar::idleUpdateNameTagPosition,
    # llvoavatar.cpp: FSNameTagZOffsetCorrection / 10.f. The default remains zero.
    p=b+'scene/mod.rs'
    edit(p,'    pub fov_y: f32,','    pub fov_y: f32,\n    pub twilight_name_tag_offset: f32,')
    edit(p,'            fov_y: 1.0,','            fov_y: 1.0,\n            twilight_name_tag_offset: 0.0,')
    edit(p,'        root+offset+Vec3::Z*0.18','        root+offset+Vec3::Z*(0.18+self.twilight_name_tag_offset)')
    p=b+'ui/quick_prefs.rs';s=read(p)
    s=s.replace('    Bandwidth,\n}','    Bandwidth,\n    TagsOffset,\n}',1)
    s=s.replace('pub const ROWS: [Slot; 5] = [Slot::DrawDistance, Slot::Particles, Slot::PhysicsDetail, Slot::Lod, Slot::Avatars];','pub const ROWS: [Slot; 6] = [Slot::DrawDistance, Slot::Particles, Slot::PhysicsDetail, Slot::Lod, Slot::Avatars, Slot::TagsOffset];')
    s=s.replace('Slot::Bandwidth => aurora_i18n::tr!("ui-options-maximum-bandwidth"),','Slot::Bandwidth => aurora_i18n::tr!("ui-options-maximum-bandwidth"),\n            Slot::TagsOffset => aurora_i18n::tr!("twilight-quick-tags-offset"),',1)
    s=s.replace('Slot::Bandwidth => aurora_i18n::tr!("ui-options-maximum-bandwidth-hint"),','Slot::Bandwidth => aurora_i18n::tr!("ui-options-maximum-bandwidth-hint"),\n            Slot::TagsOffset => aurora_i18n::tr!("twilight-quick-tags-offset-help"),',1)
    s=s.replace('Slot::Bandwidth => 50.0..=f64::from(aurora_net::throttle::DEFAULT_KBPS),','Slot::Bandwidth => 50.0..=3000.0,\n            Slot::TagsOffset => -5.0..=5.0,',1)
    s=s.replace('Slot::DrawDistance | Slot::Avatars => None,','Slot::DrawDistance | Slot::Avatars => None,\n            Slot::TagsOffset => Some(1.0),',1)
    s=s.replace('Slot::Bandwidth => f64::from(s.bandwidth_kbps),','Slot::Bandwidth => f64::from(s.bandwidth_kbps),\n            Slot::TagsOffset => f64::from(s.twilight_name_tag_offset),',1)
    s=s.replace('Slot::Bandwidth => s.bandwidth_kbps = value.round() as u32,','Slot::Bandwidth => s.bandwidth_kbps = value.round() as u32,\n            Slot::TagsOffset => s.twilight_name_tag_offset = value.round() as i32,',1)
    s=s.replace('            Slot::Bandwidth => edit!(bandwidth_kbps),','            Slot::Bandwidth => edit!(bandwidth_kbps),\n            Slot::TagsOffset => edit!(twilight_name_tag_offset),',1)
    s=s.replace('    pub changed: bool,','    pub changed: bool,\n    pub full_settings: bool,',1)
    s=s.replace('Vec2::new(WIDTH, 420.0))\n            .auto_height()','Vec2::new(WIDTH, 620.0))\n            .steady_size()',1)
    s=s.replace('        Floater::new(WINDOW, aurora_i18n::tr!("toolbar-command-quickprefs"), pos, Vec2::new(WIDTH, 620.0))\n            .steady_size()\n            .show(ctx, p, open, |ui| {','        let mut floater=Floater::new(WINDOW, aurora_i18n::tr!("toolbar-command-quickprefs"), pos, Vec2::new(WIDTH, 620.0)).steady_size();\n        floater.min_size=Vec2::new(500.0,300.0);\n        floater.show(ctx, p, open, |ui| {',1)
    s=s.replace('        floater.show(ctx, p, open, |ui| {\n                ui.spacing_mut()', '        floater.show(ctx, p, open, |ui| {\n                egui::ScrollArea::vertical().id_salt("twilight-native-quick-prefs").auto_shrink([false,false]).show(ui,|ui| {\n                ui.spacing_mut()',1)
    s=s.replace('                widgets::divider(ui, p);\n                // the fixed part:', '''                let mut unavailable=false;
                ui.add_enabled(false,egui::Checkbox::new(&mut unavailable,aurora_i18n::tr!("twilight-quick-cursor-color")))
                    .on_disabled_hover_text(aurora_i18n::tr!("twilight-quick-cursor-unavailable"));
                widgets::divider(ui, p);
                // the fixed part:''',1)
    s=s.replace('                env.weather_open = weather_open;','''                env.weather_open = weather_open;
                widgets::collapsing(ui,p,"twilight-quick-extras",aurora_i18n::tr!("twilight-menu-twilight"),false,|ui| {
                    out.changed |= ui.checkbox(&mut settings.twilight_auto_graphics,aurora_i18n::tr!("twilight-auto-graphics")).changed();
                    out.changed |= ui.checkbox(&mut settings.twilight_club_mode,aurora_i18n::tr!("twilight-club-mode")).changed();
                    out.changed |= ui.checkbox(&mut settings.twilight_club_friends,aurora_i18n::tr!("twilight-club-friends")).changed();
                    out.changed |= ui.checkbox(&mut settings.twilight_club_freeze,aurora_i18n::tr!("twilight-club-freeze")).changed();
                    out.changed |= ui.checkbox(&mut settings.twilight_perf_alerts,aurora_i18n::tr!("twilight-lag-alerts")).changed();
                    out.changed |= ui.checkbox(&mut settings.twilight_fae_mist,aurora_i18n::tr!("twilight-quick-mist")).changed();
                });
                out.full_settings=ui.button(aurora_i18n::tr!("twilight-quick-full-settings")).clicked();
                });''',1)
    s=s.replace('Slot::Bandwidth => s.bandwidth_kbps = value as u32,','Slot::Bandwidth => s.bandwidth_kbps = value as u32,\n            Slot::TagsOffset => s.twilight_name_tag_offset = value as i32,',1)
    s=s.replace('        let range = *slot.range().start()..=*slot.range().end();','''        let limits=crate::graphics_safety::current();
        let end=match slot {
            Slot::DrawDistance=>(*slot.range().end()).min(f64::from(limits.draw_distance)),
            Slot::Avatars=>(*slot.range().end()).min(f64::from(limits.avatars)),
            _=>*slot.range().end(),
        };
        let range = *slot.range().start()..=end;''',1)
    s=s.replace('            .custom_parser(aurora_i18n::parse_number)\n            .suffix(slot.suffix())','            .clamping(egui::SliderClamping::Edits)\n            .custom_parser(aurora_i18n::parse_number)\n            .suffix(slot.suffix())',1)
    s=s.replace('Slot::Bandwidth => s.bandwidth_kbps = value as u32,','Slot::Bandwidth => s.bandwidth_kbps = value.min(3000.0) as u32,',1)
    # Correct the port's documented subset and its default-row assertion.
    s=s.replace('here seven of its\n//! nine default ones','here eight of its\n//! nine default ones')
    s=s.replace('FSNameTagZOffsetCorrection ("Tags Offset") and\n//! DebugShowColor','DebugShowColor')
    write(p,s)
    p=b+'app/quick_prefs.rs'
    edit(p,'        self.panels.quick_prefs = open;','''        self.panels.quick_prefs = open;
        if out.full_settings {self.options_ui.open(ui::options::Page::Graphics,0);self.panels.settings=true;self.panels.quick_prefs=false;}''')
    for lang,values in json.loads((root/'overlay/shared_ui_locales.json').read_text()).items():
        p=f'crates/aurora-i18n/locales/{lang}.ftl';source=read(p)
        source+='\n# Twilight shared interface\n'+''.join(key+' = '+value+'\n'for key,value in values.items());write(p,source)
    write('NOTICE.md',read('NOTICE.md')+'\n\n### Additional Firestorm name-tag credit\nAnsariel: the optional name-tag Z offset follows LLVOAvatar::idleUpdateNameTagPosition in Firestorm’s indra/newview/llvoavatar.cpp (FSNameTagZOffsetCorrection / 10). Twilight files: crates/aurora-viewer/src/scene/mod.rs and ui/quick_prefs.rs. The existing port licensing applies.\n')
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'\n\n### Shared interface and native Quick Preferences\nA one-time settings migration copies Chat opacity into active/inactive windows, menus, bars and pie menus. A new transparency master switch uses the existing disable-glass path, preserving saved opacity values and keeping text/images solid. Enter requests keyboard release after native sending and returns world control while chat stays visible. Twilight and legacy Quick Preferences entry points share ui/quick_prefs.rs and its real hover/network/complexity/environment handlers. Name-tag offset follows the legacy 10 cm increments. Color Under Cursor is visibly unavailable, rather than a fake control.\n')
    write('TASKS.md',read('TASKS.md')+'\n\n## Shared interface follow-up\n- [x] Match initial menu/window transparency to Chat and expose a master switch.\n- [x] Enter sends through native handling and returns world control without hiding Chat.\n- [x] Route every Quick Preferences entry point to the native legacy-style panel.\n- [x] Add the legacy name-tag Z adjustment; preserve native environment/RLVa checks.\n- [ ] Renderer support for Color Under Cursor (control clearly unavailable).\n- [ ] Human verify chat/camera handoff, transparency and quick preferences in-world.\n')
