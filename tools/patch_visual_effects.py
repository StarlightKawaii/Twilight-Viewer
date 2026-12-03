"""Make enhanced local effects an explicit, default-off Twilight choice."""


def apply(root, read, write, edit):
    b = 'crates/aurora-viewer/src/'
    path = b+'settings.rs'
    edit(path, 'pub mod stream_list;', 'pub mod stream_list;\nmod twilight_visual_effects;')
    edit(path, 'pub struct Settings {', '''pub struct Settings {
    /// Master switch for optional local rendering enhancements; opt-in.
    pub twilight_visual_effects: bool,''')
    edit(path, '        Settings {\n            twilight_first_person:', '        Settings {\n            twilight_visual_effects: false,\n            twilight_first_person:')
    edit(path, '        aurora_render::RenderSettings {\n            vr_gamma:', '        self.twilight_render_effects(aurora_render::RenderSettings {\n            vr_gamma:')
    edit(path, '''            oit: self.blend_order == crate::graphics_presets::BLEND_ORDER_STOCHASTIC,
        }
    }''', '''            oit: self.blend_order == crate::graphics_presets::BLEND_ORDER_STOCHASTIC,
        })
    }''')
    write(b+'settings/twilight_visual_effects.rs', (root/'overlay/twilight_visual_effects.rs').read_text())

    path = b+'app.rs'
    edit(path, 'crate::scene::blend_order::set_user(self.settings.blend_order,', 'crate::scene::blend_order::set_user(self.settings.twilight_blend_order(),')
    edit(path, 'self.settings.water_effects.render(),', 'self.settings.twilight_water_effects(),')
    edit(path, 'bloom: if self.settings.bloom {', 'bloom: if self.settings.twilight_effect(self.settings.bloom) {')
    edit(path, '                self.settings.volumetric_clouds,', '                self.settings.twilight_effect(self.settings.volumetric_clouds),')

    path = b+'app/movement.rs'
    edit(path, 'self.settings.water_effects.render(), level, ground)', 'self.settings.twilight_water_effects(), level, ground)')
    path = b+'app/snapshot.rs'
    edit(path, 'let bloom = if self.settings.bloom {', 'let bloom = if self.settings.twilight_effect(self.settings.bloom) {')
    edit(path, 'aurora_render::contact_tile_reach(self.settings.contact_shadows, scale)', 'aurora_render::contact_tile_reach(self.settings.twilight_effect(self.settings.contact_shadows), scale)')
    edit(path, 'aurora_render::soft_shadow_tile_reach(self.settings.soft_shadows)', 'aurora_render::soft_shadow_tile_reach(self.settings.twilight_effect(self.settings.soft_shadows))')

    path = b+'ui/options/pages/graphics.rs'
    edit(path, 'pub fn page(cx: &mut Cx, tab: usize) {', '''pub fn page(cx: &mut Cx, tab: usize) {
    if tab != 0 && !cx.s.twilight_visual_effects {
        cx.note(aurora_i18n::tr!("twilight-visual-effects-off"));
    }''')
    edit(path, '    cx.group(tr!("ui-options-presets"), |cx| {\n        let p = cx.p;', '''    cx.group(tr!("ui-options-presets"), |cx| {
        cx.toggle(
            tr!("twilight-visual-effects"),
            tr!("twilight-visual-effects-help"),
            &field!(twilight_visual_effects),
        );
        let p = cx.p;''')

    write('ARCHITECTURE.md', read('ARCHITECTURE.md') + '''

## Twilight optional visual effects

`settings/twilight_visual_effects.rs` resolves the local, default-off
`twilight_visual_effects` switch at the renderer boundary. Saved individual
choices survive toggling it. Frame parameters, transparency sorting, water
contacts and photo tile guards use the same gate. Fae arrival mist and cheap
colour/specular adjustments stay independent. The Graphics quality page uses
the shared preferences row, including search, reset and modified tracking.
''')
    write('TASKS.md', read('TASKS.md') + '''

## Twilight local follow-up

- Twilight Visual Effects: default-off master for expensive optional lighting,
  shadows, bloom, ray tracing, transparency, volumetric clouds and water.
  Individual settings are retained; fae mist stays independently default-on.
  Local policy regression coverage is in `tests/visual_effects_harness.rs` of
  the Twilight wrapper. Live-world FPS comparison remains for the human.
''')
