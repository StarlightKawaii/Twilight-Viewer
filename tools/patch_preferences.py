"""Attachment actions, explicit hardware recommendation and transparency controls."""

def apply(root, read, write, edit):
    b = 'crates/aurora-viewer/src/'
    write(b+'app/twilight_attachments.rs',(root/'overlay/attachment_menu.rs').read_text())
    edit(b+'app.rs','mod twilight_menu;','mod twilight_menu;\nmod twilight_attachments;')
    write(b+'twilight_preferences_tests.rs',(root/'overlay/preferences_tests.rs').read_text())
    edit(b+'main.rs','mod twilight_navigation;','mod twilight_navigation;\n#[cfg(test)] mod twilight_preferences_tests;')
    path=b+'ui/options/tests.rs'
    write(path,read(path)+'\n'+(root/'overlay/options_preference_tests.rs').read_text())
    write(b+'ui/options/pages/twilight_transparency.rs',(root/'overlay/options_transparency.rs').read_text())
    edit(b+'ui/options/pages.rs','pub mod appearance;','pub mod appearance;\nmod twilight_transparency;')
    edit(b+'ui/options/pages.rs','            aurora_i18n::tr!("extra-skin"),','            aurora_i18n::tr!("extra-skin"),\n            aurora_i18n::tr!("twilight-transparency"),')
    path=b+'ui/options/pages/appearance.rs'
    edit(path,'        1 => colors(cx),','        1 => colors(cx),\n        3 => super::twilight_transparency::page(cx),')
    edit(path,'            opacity(cx);\n','')
    text=read(path)
    start=text.index('/// How much of the world shows through')
    end=text.index('/// The accent, background and text',start)
    write(path,text[:start]+text[end:])
    path=b+'settings.rs'
    edit(path,'    pub floating_text_background_opacity: f32,','    pub floating_text_background_opacity: f32,\n    /// Local opacity of object hover text, including HUDs and highlighted text.\n    pub floating_text_opacity: f32,')
    edit(path,'            floating_text_background_opacity: 0.75,','            floating_text_background_opacity: 0.75,\n            floating_text_opacity: 1.0,')
    edit(path,'        self.floating_text_background_opacity = finite(self.floating_text_background_opacity, 0.0, 1.0, 0.75);','        self.floating_text_background_opacity = finite(self.floating_text_background_opacity, 0.0, 1.0, 0.75);\n        self.floating_text_opacity = finite(self.floating_text_opacity, 0.0, 1.0, 1.0);')
    path=b+'ui/hud.rs'
    edit(path,'pub fn draw_attachments(ctx: &egui::Context, world: &World, scene: &Scene) {','pub fn draw_attachments(ctx: &egui::Context, world: &World, scene: &Scene, settings: &crate::settings::Settings) {')
    edit(path,'let color = Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]);','let color = Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (c[3] as f32 * settings.floating_text_opacity).round() as u8);')
    edit(path,'let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;','let a = (alpha.clamp(0.0, 1.0) * settings.floating_text_opacity * 255.0).round() as u8;')
    edit(path,'let alpha = if highlighted { 255.0 } else { c[3] as f32 * fade };','let alpha = (if highlighted { 255.0 } else { c[3] as f32 * fade }) * settings.floating_text_opacity;')
    edit(b+'app.rs','ui::hud::draw_attachments(&ctx, &self.world, &self.scene);','ui::hud::draw_attachments(&ctx, &self.world, &self.scene, &self.settings);')
    edit(b+'ui/floating_text_tests.rs','hud::draw_attachments(ui.ctx(), &world, &scene);','hud::draw_attachments(ui.ctx(), &world, &scene, &crate::settings::Settings::default());')
    path=b+'ui/options.rs'
    edit(path,'    pub vram: (Option<u64>, Option<u64>, bool),','    pub vram: (Option<u64>, Option<u64>, bool),\n    pub recommended_graphics: Option<crate::graphics_presets::Preset>,')
    edit(path,'        self.vram = from.vram;','        self.vram = from.vram;\n        self.recommended_graphics = from.recommended_graphics;')
    path=b+'app/gpu_recovery.rs'
    edit(path,'        self.options_ui.vram = (renderer.info.dedicated_mb, renderer.info.shared_mb, renderer.info.integrated);','''        self.options_ui.vram = (renderer.info.dedicated_mb, renderer.info.shared_mb, renderer.info.integrated);
        use sysinfo::{MemoryRefreshKind, RefreshKind, System};
        let system = System::new_with_specifics(RefreshKind::nothing().with_memory(MemoryRefreshKind::nothing().with_ram()));
        let system_mb = Some(system.total_memory() / 1024 / 1024).filter(|&mb| mb > 0);
        self.options_ui.recommended_graphics = Some(crate::graphics_presets::Preset::for_machine(
            renderer.info.integrated, renderer.info.vram_mb, system_mb,
        ));''')
    path=b+'graphics_presets.rs'
    edit(path,'    /// The Weather quality a level sets.','''    /// Explicit recommendation, shared by first launch and the preferences button.
    pub fn apply_recommended(self, s: &mut Settings) {
        let glow = s.glow;
        self.apply(s);
        if cfg!(target_os = "macos") && self == Preset::Medium {
            mac_mid_high::apply(s);
        }
        s.glow = glow;
    }

    /// The Weather quality a level sets.''')
    path=b+'app.rs'
    text=read(path)
    start=text.index('            level.apply(&mut self.settings);',text.index('if std::mem::take(&mut self.settings.new_profile)'))
    end=text.index('            apply_test_overrides',start)
    write(path,text[:start]+'            level.apply_recommended(&mut self.settings);\n'+text[end:])
    path=b+'ui/options/pages/graphics.rs'
    edit(path,'        let p = cx.p;\n        cx.wide().keywords(tr!("ui-options-preset-custom"))','''        let p = cx.p;
        cx.wide().row_with(tr!("twilight-graphics-recommended"),tr!("twilight-graphics-recommended-help"),&Nothing,|ui,s,st,_| {
            if ui.add_enabled(st.recommended_graphics.is_some(),egui::Button::new(tr!("twilight-graphics-recommended"))).clicked()
                && let Some(level)=st.recommended_graphics {
                level.apply_recommended(s);
                true
            } else {false}
        });
        cx.wide().keywords(tr!("ui-options-preset-custom"))''')
    # Frame art must follow the same alpha as its native floater surface.
    path=b+'ui/widgets.rs'
    edit(path,'super::twilight_fae::border(ctx,response.response.layer_id,response.response.rect);','super::twilight_fae::border_with_opacity(ctx,response.response.layer_id,response.response.rect,opacity);')
    edit(path,'        if super::twilight_screen::handles(ctx,self.id) {','        if super::twilight_screen::profile_hidden(ctx,self.id) {return None;}\n        if super::twilight_screen::handles(ctx,self.id) {')
    path=b+'ui/profile.rs'
    # Both supported profile layouts reuse the same native body and its save/close checks.
    edit(path,'                    widgets::expand_floater(ctx, &win_id);','                    super::twilight_screen::profile_opened(ctx,&win_id);\n                    widgets::expand_floater(ctx, &win_id);')
    edit(path,'                widgets::expand_floater(ctx, &win_id);\n            }\n            let name = world.social.name_in(w.scope, &w.id);','                super::twilight_screen::profile_opened(ctx,&win_id);\n                widgets::expand_floater(ctx, &win_id);\n            }\n            let name = world.social.name_in(w.scope, &w.id);')

