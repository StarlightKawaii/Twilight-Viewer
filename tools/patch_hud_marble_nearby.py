"""Keep HUD text independent of GPU geometry; colour-following marble and nearby list."""

def apply(root, read, write, edit):
    b='crates/aurora-viewer/src/'
    write(b+'ui/twilight_surface.rs',(root/'overlay/twilight_surface.rs').read_text())
    write(b+'ui/nearby_overlay.rs',(root/'overlay/nearby_overlay.rs').read_text())
    edit(b+'ui/mod.rs','pub(crate) mod twilight_surface;','pub(crate) mod twilight_surface;\npub(crate) mod nearby_overlay;')
    path=b+'ui/hud.rs'
    edit(path,'    let own = world.objects.index_of_uuid(&world.agent_id);\n    let ppp = ctx.pixels_per_point();','    let ppp = ctx.pixels_per_point();')
    edit(path,'        if o.text_color[3] == 0 || !scene.gpu.get(idx).is_some_and(|g| g.hud && g.owner_avatar == own) {','''        // Text-only/transparent child prims can have no GPU geometry, or
        // still have its old classification after an attachment arrives.
        // The live parent chain is authoritative, including local ownership.
        if o.text_color[3] == 0 || world.hud_root(idx).is_none() || world.concealed(idx) {''')
    edit(path,'        let Some((pos, _, _)) = Scene::object_transform(world, idx, now, 0) else {\n            continue;\n        };\n        labels.push','        let Some((pos, _, true)) = Scene::object_transform(world, idx, now, 0) else {\n            continue;\n        };\n        labels.push')
    path=b+'scene/hud.rs'
    edit(path,'        if min_x.is_finite() && max_x.is_finite() {\n            self.lists.hud_view', '''        // A HUD may consist solely of invisible text-bearing prims. Its
        // labels still need a view even before any geometry is drawable.
        if let Some((text_min, text_max)) = hud_text_depth(world) {
            min_x = min_x.min(text_min);
            max_x = max_x.max(text_max);
        }
        if min_x.is_finite() && max_x.is_finite() {
            self.lists.hud_view''')
    write(path,read(path)+'''

/// HUD text is independent of mesh readiness and fully transparent faces.
fn hud_text_depth(world: &World) -> Option<(f32, f32)> {
    let now = Instant::now();
    let mut range: Option<(f32, f32)> = None;
    for (idx, o) in world.objects.texted() {
        if o.text_color[3] == 0 || world.hud_root(idx).is_none() || world.concealed(idx)
            || !world.rlva.hover_visible(o.full_id, true) { continue; }
        let Some((pos, _, true)) = Scene::object_transform(world, idx, now, 0) else { continue };
        if !pos.is_finite() { continue; }
        range = Some(range.map_or((pos.x-0.1,pos.x+0.1), |(lo,hi)| (lo.min(pos.x-0.1),hi.max(pos.x+0.1))));
    }
    range
}
''')
    path=b+'ui/minimap.rs'
    edit(path,'pub struct MiniMap {','pub struct MiniMap {\n    /// Present only when the standalone map was drawn this frame.\n    pub(crate) shown_rect: Option<Rect>,')
    edit(path,'        let mut actions = Vec::new();\n        if !*open {','        self.shown_rect = None;\n        let mut actions = Vec::new();\n        if !*open {')
    edit(path,'                actions = self.draw(ui, p, world, tiles, cam, opts, size, true);','                actions = self.draw(ui, p, world, tiles, cam, opts, size, true);\n                self.shown_rect = Some(ui.min_rect());')
    edit(path,'        if actions.iter().any(|a| matches!(a, MiniMapAction::Close)) {','        if self.shown_rect.is_some() {\n            self.shown_rect = ctx.memory(|m| m.area_rect(id));\n        }\n        if actions.iter().any(|a| matches!(a, MiniMapAction::Close)) {')
    path=b+'app.rs'
    edit(path,'                self.panels.minimap = open;\n                }\n                for ma in mini {','''                self.panels.minimap = open;
                if open && self.settings.twilight_mmo_interface
                    && let Some(rect) = self.minimap_ui.shown_rect {
                    ui::nearby_overlay::show(&ctx, &p, &self.world, &self.radar, &self.settings.radar, rect);
                }
                }
                for ma in mini {''')
    path=b+'graphics_presets.rs'
    edit(path,'        s.glow = glow;\n    }\n\n    /// The Weather quality a level sets.','''        // Keep the requested scene detail without replacing the GPU's
        // recommendation with one computer's exported settings profile.
        if matches!(self, Preset::Medium | Preset::High | Preset::Deluxe) {
            s.lod_factor = 4.0;
        }
        s.glow = glow;
    }

    /// The Weather quality a level sets.''')
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'''

## Twilight HUD labels, marble and nearby list

HUD labels use the live local HUD parent chain rather than GPU mesh flags.
`scene/hud.rs::hud_text_depth` includes text-only HUDs in the projection;
`ui/hud.rs::draw_attachments` keeps visibility, RLVa and opacity checks.
`ui/twilight_surface.rs` caches procedural engraved marble independently for
panel and bar RGB, including root panel layers and square toolbar strips.
`ui/nearby_overlay.rs` presents the existing radar below the map's actual
visible rect, sorted by known distance, with native name/restriction rules.
The recommendation action keeps the detected GPU's preset values and the
requested high scene LOD, without applying an exported reference-machine profile.
''')
    write('TASKS.md',read('TASKS.md')+'''

## Twilight HUD and surface follow-up

- Draw local HUD labels without requiring a GPU mesh/classification, including
  text-only HUDs; preserve RLVa, concealed bridge and opacity restrictions.
- Use theme-coloured engraved marble on toolbar, menu and window backgrounds.
- Place a collapsible, scrolling nearby list under the visible minimap using
  existing radar data and privacy rules, including unknown distances.
- Keep suggested graphics hardware-based, with the requested high scene LOD.
- Live Little Days HUD labels and layout still require human confirmation.
''')
    write(b+'ui/compass.rs',(root/'overlay/compass.rs').read_text())
    edit(b+'ui/mod.rs','pub(crate) mod nearby_overlay;','pub(crate) mod nearby_overlay;\npub(crate) mod compass;')
    path=b+'ui/minimap.rs'
    edit(path,'pub struct MiniMap {','pub struct MiniMap {\n    /// Circular only in the standalone map, not embedded maps.\n    circular: bool,')
    edit(path,'                let size = ui.available_size().max(vec2(60.0, 60.0));\n                actions = self.draw(ui, p, world, tiles, cam, opts, size, true);','''                let size = Vec2::splat(ui.available_size().min_elem().max(60.0));
                self.circular = true;
                actions = self.draw(ui, p, world, tiles, cam, opts, size, true);
                self.circular = false;''')
    edit(path,'            .inner_margin(egui::Margin::same(2));\n        // like the floaters','            .inner_margin(egui::Margin::same(2))\n            .fill(Color32::TRANSPARENT).shadow(egui::Shadow::NONE);\n        // like the floaters')
    edit(path,'        let painter = ui.painter_at(rect);\n        let now = Instant::now();','''        let painter = ui.painter_at(rect);
        let start = painter.add(egui::Shape::Noop);
        let circular = self.circular;
        let inside = !circular || resp.hover_pos().is_some_and(|at| super::compass::contains(rect, at));
        if circular {
            painter.circle_filled(rect.center(), rect.width().min(rect.height()) * 0.5,
                Color32::from_rgba_unmultiplied(p.panel.r(), p.panel.g(), p.panel.b(), (super::surface_opacity::minimap()*255.0).round() as u8));
        }
        let now = Instant::now();''')
    text=read(path).replace('interactive && resp.hovered()', 'interactive && resp.hovered() && inside')
    text=text.replace('self.dragging = interactive && resp.dragged();','self.dragging = interactive && resp.dragged() && (inside || self.dragging);')
    text=text.replace('        let pointer = resp.hover_pos();','        let pointer = resp.hover_pos().filter(|at| !circular || super::compass::contains(rect, *at));')
    write(path,text)
    edit(path,'        draw_directions(&painter, rect, rot);','''        if circular {
            let end = painter.add(egui::Shape::Noop);
            super::compass::clip(&painter, start, end, rect.shrink(18.0));
            super::compass::ring(&painter, p, rect, rot);
        } else { draw_directions(&painter, rect, rot); }''')
    edit(path,'        if resp.double_clicked()\n            && let Some(m) = resp.interact_pointer_pos()','        if resp.double_clicked()\n            && let Some(m) = resp.interact_pointer_pos().filter(|at| !circular || super::compass::contains(rect, *at))')
    edit(path,'        if resp.secondary_clicked()\n            && let Some(m) = resp.interact_pointer_pos()','        if circular && !inside && resp.secondary_clicked() { self.popup = None; }\n        if resp.secondary_clicked()\n            && let Some(m) = resp.interact_pointer_pos().filter(|at| !circular || super::compass::contains(rect, *at))')
    path=b+'app.rs'
    edit(path,'                    ui::nearby_overlay::show(&ctx, &p, &self.world, &self.radar, &self.settings.radar, rect);','''                    let save = ui::nearby_overlay::show(&ctx, &p, &self.world, &self.radar, &self.settings.radar, rect, &mut self.settings.maps.twilight_nearby_range);
                    if save && !self.demo { self.settings.save(); }''')
    path=b+'settings.rs'
    edit(path,'pub struct MapSettings {','pub struct MapSettings {\n    /// Nearby compass list range in metres, capped by region shout range.\n    pub twilight_nearby_range: f32,')
    edit(path,'        MapSettings {\n            mini_scale: 128.0,','        MapSettings {\n            twilight_nearby_range: 100.0,\n            mini_scale: 128.0,')
    import json
    for lang, additions in json.loads((root/'overlay/nearby_locales.json').read_text()).items():
        rel='crates/aurora-i18n/locales/'+lang+'.ftl'
        write(rel,read(rel)+'\n# Twilight nearby range\n'+''.join(key+' = '+value+'\n' for key,value in additions.items()))
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'''
`ui/compass.rs` clips only the standalone map paint range to a 64-edge circle,
interpolating UVs and vertex colours; embedded maps stay rectangular. Its
compass bezel uses the same rotation as the map. Nearby rows have no panel;
a two-radius soft outline follows light/dark theme ink. The saved range
slider runs from zero to native region shout range, marking whisper and chat.
Unknown ranges are omitted from a finite-radius list. No new requests are sent.
''')
    path=b+'scene/mod.rs'
    edit(path,'    pub hud: bool,','''    pub hud: bool,
    /// HUD classification used when the current faces were built. Keeping
    /// it separate survives geometry that is still loading on attachment.
    built_hud: bool,''')
    edit(path,'        let why = still_check::RebuildWhy {\n            material: o.material_dirty,','''        let why = still_check::RebuildWhy {
            // HUDs do not auto-mask binary textures. Parent changes must
            // refresh face modes even when the mesh/material IDs stay put.
            material: o.material_dirty || self.gpu[idx].built_hud != hud,''')
    edit(path,'        g.built_faces = geom.faces.iter().filter(|f| f.is_some()).count();','        g.built_faces = geom.faces.iter().filter(|f| f.is_some()).count();\n        g.built_hud = g.hud;')
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'''
`ObjGpu::built_hud` records the attachment classification of built faces,
independently of the current transform flags. A HUD/world transition forces
material-mode rebuilding even across pending geometry; binary textures can
no longer retain a stale world auto-mask pass after becoming a HUD.
''')
