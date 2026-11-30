"""Twilight's own navigation, shared MMO workspace and macOS input handoff."""
import re


def apply(root, read, write, edit):
    b='crates/aurora-viewer/src/'
    app,settings=b+'app.rs',b+'settings.rs'
    edit(settings,'            show_people: true,','            show_people: false,')
    edit(app,'                if self.camera.mouselook() && !vr_active {','                if self.camera.mouselook() && !vr_active && !self.twilight_pointer_free() {')
    mini_start=read(app).index('                let mut open = self.panels.minimap;\n                mini.extend(self.minimap_ui.window(')
    mini_end=read(app).index('                for ma in mini {',mini_start)
    mini=read(app)[mini_start:mini_end]
    write(app,read(app)[:mini_start]+'''                // Keep the corner map available in the world, without covering
                // full pages or forgetting the user's map-open preference.
                if !(self.settings.twilight_mmo_interface && (self.twilight_input.workspace.is_some() || self.panels.settings || self.panels.snapshot)) {
'''+mini+'                }\n'+read(app)[mini_end:])
    # Copy each original module through the same manifest as all other edits.
    modules={
        'main_menu.rs':'app/twilight_menu.rs',
        'dressing_state.rs':'twilight_dressing.rs',
        'dressing_ui.rs':'ui/twilight_equipment.rs',
        'navigation_model.rs':'twilight_navigation.rs',
        'menu_twilight.rs':'ui/bars/twilight.rs',
        'settings_navigation.rs':'ui/options/twilight_navigation.rs',
        'twilight_art.rs':'ui/twilight_art.rs',
        'fae_widgets.rs':'ui/twilight_fae.rs',
        'twilight_screen.rs':'ui/twilight_screen.rs',
        'maps_settings.rs':'ui/options/pages/maps.rs',
    }
    for src,dst in modules.items(): write(b+dst,(root/'overlay'/src).read_text())
    edit(b+'main.rs','mod twilight_acoustics;','mod twilight_acoustics;\nmod twilight_navigation;\nmod twilight_dressing;')
    edit(app,'mod twilight;','mod twilight;\nmod twilight_menu;')
    edit(b+'ui/mod.rs','pub mod bars;','pub mod bars;\npub(crate) mod twilight_art;\npub(crate) mod twilight_screen;\npub(crate) mod twilight_equipment;')
    edit(b+'ui/mod.rs','pub(crate) mod twilight_art;','pub(crate) mod twilight_art;\npub(crate) mod twilight_fae;')
    edit(b+'theme.rs','            button_radius: 2,','            button_radius: 10,')
    edit(b+'theme.rs','            window_radius: 3,','            window_radius: 18,')
    edit(app,'    twilight_input: twilight::TwilightInput,','    twilight_input: twilight::TwilightInput,\n    twilight_dressing: crate::twilight_dressing::Dressing,')
    edit(app,'            twilight_input: Default::default(),','            twilight_input: Default::default(),\n            twilight_dressing: Default::default(),')
    edit(app,'        self.twilight_scripts_frame();','        self.twilight_scripts_frame();\n        let dressing_open=(self.panels.inventory || self.panels.appearance) && self.in_world();\n        self.twilight_dressing.update(&self.world,&mut self.scene,&self.egui_ctx,dressing_open);\n        if dressing_open {ui::twilight_equipment::publish(&self.egui_ctx,&self.world);}')
    edit(b+'shape_editor/mod.rs','mod preview;','pub(crate) mod preview;')
    write(b+'shape_editor/preview.rs',read(b+'shape_editor/preview.rs')+'\n'+(root/'overlay/dressing_prims.rs').read_text())
    appearance=b+'ui/appearance.rs'
    edit(appearance,'pub struct AppearanceUi {','pub struct AppearanceUi {\n    twilight_list_mode: bool,\n')
    edit(appearance,'    floater.show(ctx, p, open, |ui| {','''    floater.show(ctx, p, open, |ui| {
        if !st.twilight_list_mode {
            if crate::ui::twilight_equipment::draw(ui,p) {st.twilight_list_mode=true;}
            return;
        }
        if ui.button("Back to avatar preview").clicked() {st.twilight_list_mode=false;}''')
    write(appearance,read(appearance)+'\nimpl AppearanceUi {pub(crate) fn twilight_open_outfits(&mut self) {self.twilight_list_mode=true;}}\n')
    inventory=b+'ui/inventory.rs'
    text=read(inventory)
    start=text.index('    floater.show(ctx, p, open, |ui| {\n        ui.horizontal_wrapped')
    end=text.index('    });\n    if widen {',start)
    native=text[start+len('    floater.show(ctx, p, open, |ui| {\n'):end]
    wrapper='''    floater.show(ctx,p,open,|ui| {
        let detached=crate::ui::twilight_screen::detached(ctx);
        if ui.button(if detached {"Combine with Appearance"} else {"Separate Inventory"}).clicked() {
            crate::ui::twilight_screen::set_detached(ctx,!detached);
        }
        let split=!detached && crate::ui::twilight_screen::handles(ctx,"inventory");
        let available=ui.available_size();
        ui.horizontal_top(|ui| {
            let left=if split {(available.x*0.36).max(290.0)} else {available.x};
            ui.allocate_ui_with_layout(Vec2::new(left,available.y),egui::Layout::top_down(egui::Align::Min),|ui| {
'''+native+'''
            });
            if split {
                ui.separator();
                ui.allocate_ui_with_layout(Vec2::new((available.x-left-20.0).max(100.0),available.y),egui::Layout::top_down(egui::Align::Min),|ui| {
                    if crate::ui::twilight_equipment::draw(ui,p) {
                        ctx.data_mut(|d|d.insert_temp(egui::Id::unique("twilight-open-outfits"),true));
                    }
                });
            }
        });
'''
    write(inventory,text[:start]+wrapper+text[end:])
    # Native page bodies share one central window, retaining state and permissions.
    widgets=b+'ui/widgets.rs'
    edit(widgets,'        super::layout::set_partial_outside(ctx, egui::Id::unique(self.id), self.partial_outside);','''        if super::twilight_screen::handles(ctx,self.id) {
            if close_asked(ctx,self.id) { *open=false; }
            return super::twilight_screen::show(ctx,p,open,body);
        }
        super::layout::set_partial_outside(ctx, egui::Id::unique(self.id), self.partial_outside);''')
    edit(widgets,'            slot.shown(ctx, response.response.rect, minimized);','''            slot.shown(ctx, response.response.rect, minimized);
            if !minimized && matches!(self.id,"preferences"|"inventory"|"conversations"|"twilight-quick-prefs"|"appearance") {
                super::twilight_fae::border(ctx,response.response.layer_id,response.response.rect);
            }''')
    edit(widgets,'            .default_pos(self.default_pos)\n            .resizable(false);','''            .default_pos(self.default_pos)
            .resizable(false);
        if self.id=="preferences" {w=w.max_size(work.size()*Vec2::new(0.90,0.90));}''')
    bars=b+'ui/bars.rs'
    edit(bars,'mod graphics;','mod graphics;\nmod twilight;')
    edit(bars,'pub enum BarAction {','''pub enum BarAction {
    TwilightQuick,
    TwilightAssets,
    TwilightScripts,
    TwilightChat,
    TwilightSettings(super::options::Page,usize),''')
    text=read(bars)
    start=text.index('    menu::submenu(',text.index('fn main_menus('))
    # Replace the complete legacy menu tree, not its labels.
    fn_start=text.index('fn main_menus(')
    end=text.index('\nfn health_menu(',fn_start)
    text=text[:fn_start]+'''fn main_menus(ui:&mut egui::Ui,p:&Palette,panels:&mut Panels,st:&StatusInfo,action:&mut BarAction,_advanced:bool) {
    twilight::tree(ui,p,panels,st,action);
}

'''+text[end:]
    write(bars,text)
    edit(bars,'    let mut glass = None;\n    let bar = egui::Panel::top("nav_bar")','''    let mut glass = None;
    egui::Panel::top("twilight-workflows").frame(bar_frame(p)).exact_size(42.0).show(ui,|ui| {
        twilight::toolbar(ui,p,panels,st,&mut action);
    });
    let bar = egui::Panel::top("nav_bar")''')
    text=read(bars)
    start=text.index('                // Aurora menu (white wolf)')
    end=text.index("                // Firestorm's notification well",start)
    write(bars,text[:start]+text[end:])
    edit(bars,'    match cmd {\n        "conversations" => toggle("conversations", &mut panels.chat),','''    match cmd {
        "twilight_assets" => return BarAction::TwilightAssets,
        "twilight_scripts" => return BarAction::TwilightScripts,
        "conversations" => return BarAction::TwilightChat,''')
    edit(bars,'        "preferences" => toggle("options", &mut panels.settings),','        "preferences" => return BarAction::TwilightSettings(super::options::Page::Layout,0),')
    edit(app,'            BarAction::None => {}','''            BarAction::None => {}
            BarAction::TwilightQuick => {self.twilight_panel_pointer(); self.twilight_input.quick_prefs=!self.twilight_input.quick_prefs;}
            BarAction::TwilightAssets => { self.twilight_panel_pointer(); self.inventory_ui.twilight_asset_workspace=true; }
            BarAction::TwilightScripts => { self.twilight_panel_pointer(); self.inventory_ui.twilight_bulk_scripts=true; }
            BarAction::TwilightChat => { if !self.twilight_close_chat() { self.start_chat(); } }
            BarAction::TwilightSettings(page,tab) => {
                self.twilight_panel_pointer(); self.panels.settings=true; self.options_ui.open(page,tab);
            }''')
    edit(app,'            BarAction::ToggleMouselook => self.toggle_mouselook(),','            BarAction::ToggleMouselook => self.twilight_toggle_view(),')
    edit(app,'            BarAction::PhotoWindow => self.photo_window_shortcut(),','            BarAction::PhotoWindow => self.twilight_photo(),')
    # Six labelled quick actions replace the long inherited strip of icons.
    skin=b+'ui/skin.rs'
    text=read(skin)
    start=text.index('            toolbar: vec![')
    end=text.index('            chat_bar_fraction:',start)
    write(skin,text[:start]+'''            toolbar: vec![
                tb("messages", "conversations", "Chat"),
                tb("folder", "inventory", "Inventory"),
                tb("map-2", "worldmap", "Map"),
                tb("tools", "build", "Build"),
                tb("camera", "snapshot", "Photo · P"),
                tb("cube", "twilight_assets", "Preview"),
            ],
'''+text[end:])
    edit(skin,'            bottom_bar_height: 30.0,','            bottom_bar_height: 40.0,')
    edit(skin,'            button_width: 40.0,','            button_width: 100.0,')
    edit(b+'ui/toolbar.rs','                mode: ButtonMode::IconsOnly,','                mode: ButtonMode::IconsWithText,')
    edit(b+'ui/toolbar/catalogue.rs','pub const COMMANDS: &[Command] = commands![','''pub const COMMANDS: &[Command] = commands![
    "twilight_assets", "cube", "twilight-asset-workspace", true;
    "twilight_scripts", "file-import", "twilight-script-title", true;''')
    edit(b+'ui/menu.rs','const ROW_H: f32 = 22.0;','const ROW_H: f32 = 30.0;')
    # Settings retain mature row handlers, in a new task-specific sidebar.
    options=b+'ui/options.rs'
    edit(options,'    let size = vec2(1120.0, 720.0).min(screen.size() - vec2(40.0, 80.0)).max(vec2(640.0, 420.0));','    let size = vec2(1060.0, 680.0).min(screen.size()*vec2(0.86,0.82)).max(vec2(640.0,420.0));')
    edit(options,'    let screen = ctx.content_rect();\n    let size = vec2(1060.0','    let screen = super::layout::work_area(ctx);\n    let size = vec2(1060.0')
    edit(options,'        pos2((screen.center().x - size.x / 2.0).max(screen.left() + 10.0), 60.0),','        screen.center()-size*0.5,')
    edit(options,'mod pages;','mod pages;\nmod twilight_navigation;')
    edit(options,'    #[default]\n    Graphics,','    Graphics,')
    edit(options,'    Layout,','    #[default]\n    Layout,\n    Maps,')
    edit(options,'    pub const ALL: [Page; 25] = [\n        Page::Aurora,','    pub const ALL: [Page; 25] = [\n        Page::Maps,')
    edit(options,'            Page::Layout => "layout",','            Page::Layout => "layout",\n            Page::Maps => "maps",')
    edit(options,'            Page::Layout => aurora_i18n::tr!("ui-options-layout"),','            Page::Layout => aurora_i18n::tr!("ui-options-layout"),\n            Page::Maps => "Maps",')
    edit(options,'            Page::Layout => aurora_i18n::tr!("ui-options-about-layout"),','            Page::Layout => aurora_i18n::tr!("ui-options-about-layout"),\n            Page::Maps => "World map, favorite places and mini map.",')
    edit(options,'            Page::Graphics => "device-desktop-filled",','            Page::Graphics => "device-desktop-filled",\n            Page::Maps => "map-2",')
    edit(options,'        self.page = page;\n        self.tab = tab;','        self.page = if page==Page::Aurora {Page::Layout} else {page};\n        self.tab = tab;')
    edit(options,'            13 => (Page::Aurora, 0),','            13 => (Page::Layout, 0),')
    text=read(options)
    start=text.index('            // Aurora, then the modified settings')
    end=text.index('            let total = st.counts.total_modified();',start)
    text=text[:start]+text[end:]
    start=text.index('            for page in Page::ALL.into_iter().skip(1) {')
    end=text.index('            ui.add_space(8.0);',start)
    text=text[:start]+'            twilight_navigation::entries(ui,p,st,searching);\n'+text[end:]
    start=text.index('        let buttons_w = if !searching && !modified_view && page == Page::Aurora {')
    end=text.index('        ui.vertical(|ui| {',start)
    text=text[:start]+'''        let buttons_w = if modified_view && st.counts.total_modified()>0 {200.0} else {0.0};
'''+text[end:]
    # No whole-viewer switch back into the inherited Aurora look.
    start=text.index('                } else {\n                    let legacy = action_button(',start)
    end=text.index('\n                }\n            });',start)
    text=text[:start]+text[end:]
    write(options,text)
    pages=b+'ui/options/pages.rs'
    edit(pages,'pub mod layout;','pub mod layout;\npub mod maps;')
    edit(pages,'        Page::Aurora => aurora::page(cx, tab),','        Page::Aurora => layout::page(cx,0),\n        Page::Maps => maps::page(cx),')
    word=b+'ui/options/pages/aurora.rs'
    text=read(word)
    start=text.index('    let mut job = egui::text::LayoutJob::default();',text.index('pub(crate) fn aurora_word('))
    end=text.index('\n}\n',start)
    text=text[:start]+'''    let _=p;
    let mut job=egui::text::LayoutJob::default();
    job.append(&text.replace("Aurora","Twilight"),0.0,egui::TextFormat::simple(font,ink));
    job'''+text[end:]
    write(word,text)
    # Ordinary UI animation switch is independent from the world arrival mist.
    edit(settings,'    pub twilight_fae_mist: bool,','    pub twilight_fae_mist: bool,\n    pub twilight_animate_ui: bool,')
    edit(settings,'            twilight_fae_mist: true,','            twilight_fae_mist: true,\n            twilight_animate_ui: false,')
    edit(settings,'            twilight_mist_strength: 0.55,','            twilight_mist_strength: 0.72,')
    text=read(settings)
    at=text.index('\n        s\n',text.index('if s.twilight_profile_version < 5'))
    text=text[:at]+'''
        if s.twilight_profile_version < 6 {
            s.twilight_profile_version=6;
            s.toolbar=None;
            s.classic_bars=true;
            s.flash_unread_conversations=false;
            s.audio.ui_sounds=false;
            s.twilight_animate_ui=false;
        }
'''+text[at:]
    write(settings,text)
    edit(app,'crate::theme::apply_motion(&self.egui_ctx, self.settings.reduce_motion);','crate::theme::apply_motion(&self.egui_ctx, self.settings.reduce_motion || !self.settings.twilight_animate_ui);')
    edit(b+'ui/options/pages/layout.rs','            cx.group(tr!("ui-options-bars"), |cx| {','''            cx.group(tr!("ui-options-bars"), |cx| {
                cx.toggle("Animate menus and windows","Optional menu movement. World mist has its own switch.",&field!(twilight_animate_ui));''')
    camera=b+'ui/options/pages/camera.rs'
    text=read(camera)
    start=text.index('            cx.group(tr!("twilight-mist-title"), |cx| {')
    end=text.index('            cx.group(tr!("common-camera-movement")',start)
    mist=text[start:end]
    write(camera,text[:start]+text[end:])
    fun=b+'ui/options/pages/fun.rs'
    edit(fun,'    let p = cx.p;','    let p = cx.p;\n'+mist)
    # Stronger visible curling motion and a long enough local reveal to see it.
    rez=b+'scene/rez.rs'
    for before,after in [('550','1200'),('800','1650')]:
        name='SWEEP_MIN' if before=='550' else 'SWEEP_MAX'
        edit(rez,f'const {name}: Duration = Duration::from_millis({before});',f'const {name}: Duration = Duration::from_millis({after});')
    for name,before,after in [('SWEEP_TAIL',60,180),('MIN_HOLOGRAM',300,800),('QUICK_SWEEP',300,1000)]:
        edit(rez,f'const {name}: Duration = Duration::from_millis({before});',f'const {name}: Duration = Duration::from_millis({after});')
    edit(rez,'pub const FADE: Duration = Duration::from_millis(150);','pub const FADE: Duration = Duration::from_millis(1200);')
    edit(rez,'let ms = 520.0 + 60.0 * height.max(0.0);','let ms = 1150.0 + 100.0 * height.max(0.0);')
    # macOS Locked already disassociates the cursor. Warping it generates
    # unwanted deltas; use native relative motion without centering it.
    hold=b+'app/cursor_hold.rs'
    edit(hold,'        if self.twilight_pointer_free() { return false; }','        if self.twilight_pointer_free() || (self.settings.twilight_mmo_interface && !self.in_world()) { return false; }')
    edit(hold,'        let focused = self.focused || self.demo && std::env::var_os("AURORA_DEMO_CAMERA").is_some();','        let focused = self.gfx.as_ref().map_or(self.focused,|g|g.window.has_focus()) || self.demo && std::env::var_os("AURORA_DEMO_CAMERA").is_some();')
    edit(hold,'        if !capture && self.cursor_hold.kind == Some(HoldKind::Mouselook) {','        if !capture && (self.cursor_hold.kind == Some(HoldKind::Mouselook) || self.settings.twilight_mmo_interface && self.camera.mouselook() && self.cursor_hold.held()) {')
    edit(hold,'    pub(super) fn set_mouselook_grab(&mut self, on: bool) {\n        if on {','''    pub(super) fn set_mouselook_grab(&mut self, on: bool) {
        if on && self.settings.twilight_mmo_interface && self.camera.mouselook() && self.vr_camera.is_none() && !self.mouselook_capture_enabled() {
            self.release_cursor(false);
            return;
        }
        if on {''')
    edit(hold,'            self.move_cursor_to_center();\n        }\n        // the windows stop seeing it now:','            if !(cfg!(target_os="macos") && self.settings.twilight_mmo_interface) { self.move_cursor_to_center(); }\n        }\n        // the windows stop seeing it now:')
    edit(hold,'    pub(super) fn recenter_mouselook_cursor(&mut self) {','    pub(super) fn recenter_mouselook_cursor(&mut self) {\n        if cfg!(target_os="macos") && self.settings.twilight_mmo_interface {return;}')
    edit(hold,'            Return::Center => self.move_cursor_to_center(),','            Return::Center => { if !(cfg!(target_os="macos") && self.settings.twilight_mmo_interface && self.camera.mouselook()) {self.move_cursor_to_center();} },')
    edit(app,'let captured = self.cursor_hold.held() && self.focused;','let captured = self.cursor_hold.held() && self.gfx.as_ref().map_or(self.focused,|g|g.window.has_focus());')
    edit(app,'self.mouselook_capture_enabled() && self.focused && !self.cursor_hold.held()','self.mouselook_capture_enabled() && self.gfx.as_ref().map_or(self.focused,|g|g.window.has_focus()) && !self.cursor_hold.held()')
    edit(app,'        self.twilight_frame();','        self.twilight_frame();\n        // Hosted, isolated test: exercise the raw-device handler, chat close,\n        // and Alt handoff. No system input is posted and no grid is used.\n        if self.demo && std::env::var_os("TWILIGHT_OFFLINE_TEST").is_some()\n            && std::env::var("TWILIGHT_DEMO_CONTROLS").as_deref()==Ok("pointer") {\n            if self.frame_count==730 {self.start_chat();}\n            if self.frame_count==731 {\n                let before=(self.world.agent.yaw,self.world.agent.pitch);\n                self.device_event(event_loop,winit::event::DeviceId::dummy(),DeviceEvent::MouseMotion {delta:(20.0,10.0)});\n                self.twilight_input.demo_chat_paused=before==(self.world.agent.yaw,self.world.agent.pitch);\n            }\n            if self.frame_count==733 {self.twilight_close_chat();}\n            if self.frame_count==745 {\n                let before=self.world.agent.yaw;\n                for _ in 0..3 {self.device_event(event_loop,winit::event::DeviceId::dummy(),DeviceEvent::MouseMotion {delta:(2.0,0.0)});}\n                let resumed=(self.world.agent.yaw-before).abs()>1e-6;\n                self.alt=true;self.mouselook_alt_cursor();\n                let before=(self.world.agent.yaw,self.world.agent.pitch);\n                self.device_event(event_loop,winit::event::DeviceId::dummy(),DeviceEvent::MouseMotion {delta:(20.0,10.0)});\n                let alt_paused=before==(self.world.agent.yaw,self.world.agent.pitch) && !self.cursor_hold.held();\n                self.alt=false;self.mouselook_alt_cursor();\n                eprintln!("twilight-input resumed={resumed} chat_paused={} alt_paused={alt_paused}",self.twilight_input.demo_chat_paused);\n            }\n        }')
    # Remove product-brand words from UI values only. IDs, compatibility
    # paths, protocol names and required source/staff acknowledgements stay.
    overrides={
        'app-mouselook-leave':'Esc · Main Menu    Hold Alt · Free mouse',
        'ui-options-layout':'Windows and menus',
        'common-preferences':'Settings',
        'ui-options-page-appearance':'Fonts and colors',
        'ui-options-accessibility':'Text and readability',
        'ui-options-fun':'Fae effects',
        'ui-options-aurora':'Windows and menus',
        'common-mouselook-m':'First / third person (V)',
    }
    return overrides


def brand_locale(text, overrides, english=False):
    lines=[]
    protected=False
    for line in text.splitlines():
        match=re.match(r'^([a-zA-Z0-9_-]+)\s*=',line)
        if match:
            key=match[1]
            protected=any(x in key for x in ['credits','contributor','staff','license','ffmpeg-pack','ao-help','ao-migrate-destination','anim-couple-ask-needs'])
        if not protected and '=' in line and not line.lstrip().startswith('#'):
            key,sep,value=line.partition('=')
            value=re.sub(r'\bAurora\b','Twilight',value)
            value=value.replace('Preferences › Twilight › Notifications','Settings › Connect › Chat › Notifications')
            if english and key.strip() in overrides: value=' '+overrides[key.strip()]
            line=key+sep+value
        elif not protected and line.startswith('    ') and not line.lstrip().startswith('#'):
            line=re.sub(r'\bAurora\b','Twilight',line)
        lines.append(line)
    return '\n'.join(lines)+'\n'
