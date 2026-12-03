"""Readable menus, guided photo controls and stable workspace panes."""
import json
from patch_workspace_inventory import function

def apply(root, read, write, edit):
    b='crates/aurora-viewer/src/'
    write(b+'ui/twilight_workflow_controls.rs',(root/'overlay/workflow_controls.rs').read_text())
    edit(b+'ui/mod.rs','pub(crate) mod twilight_asset_pane;','pub(crate) mod twilight_asset_pane;\npub(crate) mod twilight_workflow_controls;')
    edit(b+'twilight_navigation.rs','[Group::Explore, Group::World, Group::Create, Group::Photo, Group::Connect, Group::Twilight]','[Group::Twilight, Group::Explore, Group::World, Group::Create, Group::Photo, Group::Connect]')
    p=b+'ui/bars/twilight.rs'; s=read(p)
    s=s.replace(function(s,'pub(super) fn toolbar('),'''pub(super) fn toolbar(ui: &mut egui::Ui,p: &Palette,panels: &mut Panels,st: &StatusInfo,out: &mut BarAction) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x=8.0;
        ui.spacing_mut().button_padding=Vec2::new(12.0,4.0);
        for group in GROUPS {
            let response=super::super::twilight_workflow_controls::menu_heading(ui,&group.label());
            menu::dropdown(&response,p,egui::PopupCloseBehavior::CloseOnClick,|ui| {
                menu::searchable(ui,p,|ui| body(ui,p,panels,st,out,group));
            });
            ui.painter().vline(response.rect.right()+4.0,response.rect.y_range().shrink(6.0),egui::Stroke::new(1.0,p.muted.gamma_multiply(0.25)));
        }
        crate::ui::twilight_art::corner(ui);
    });
}''')
    s=s.replace('        Group::Twilight => {','''        Group::Twilight => {
            if item(ui,p,"adjustments-horizontal",aurora_i18n::tr!("twilight-menu-quick-prefs"),"") {*out=BarAction::TwilightQuick;}
            menu::separator(ui,p);''')
    a=s.index('        Group::Photo => {');z=s.index('        Group::Connect => {',a)
    s=s[:a]+'''        Group::Photo => {
            if item(ui,p,"camera",aurora_i18n::tr!("twilight-photo-open"),"P") { *out=BarAction::PhotoWindow; }
            action(ui,p,"photo_roll",panels,out);
            menu::separator(ui,p);
            menu::submenu(ui,p,"adjustments-horizontal",aurora_i18n::tr!("twilight-photo-camera-tools"),true,|ui| {
                for cmd in ["phototools","myenvironments","pose_stand"] {action(ui,p,cmd,panels,out);}
            });
            menu::submenu(ui,p,"camera-plus",aurora_i18n::tr!("twilight-photo-more-tools"),true,|ui| {
                for cmd in ["360capture","snapshot_to_disk","second_camera","director"] { action(ui,p,cmd,panels,out); }
                if menu::check(ui,p,"camera-off",aurora_i18n::tr!("twilight-photo-quiet"),st.quiet_snapshots,true) { *out=BarAction::ToggleQuietSnapshots; }
            });
        }
'''+s[z:];write(p,s)
    edit(b+'ui/bars.rs','.exact_size(42.0).show(ui,|ui| {\n        twilight::toolbar','.exact_size(34.0).show(ui,|ui| {\n        twilight::toolbar')
    # Stable workspace and centered navigation are overlaid after older templates.
    write(b+'ui/twilight_screen.rs',(root/'overlay/twilight_screen.rs').read_text())
    write(b+'ui/twilight_workspace_layout.rs',(root/'overlay/workspace_layout.rs').read_text())
    p=b+'app/twilight_menu.rs'
    edit(p,'self.panels.places = tab == Some(1);','self.panels.places = false;')
    edit(p,'ui::twilight_workspace_layout::map_panels(&self.egui_ctx, self.panels.world_map && self.panels.places);','ui::twilight_workspace_layout::map_panels(&self.egui_ctx, false);')
    edit(p,'        let panels = [\n            self.panels.inventory && !ui::twilight_screen::detached(&self.egui_ctx),','''        if self.panels.places {
            self.panels.places=false;
            self.panels.world_map=!self.rlva_refuses_shortcut(Action::WorldMap);
        }
        let panels = [
            self.panels.inventory && !ui::twilight_screen::detached(&self.egui_ctx),''')
    p=b+'ui/inventory.rs'
    edit(p,'.compact_header()\n        .help(aurora_i18n::tr!("ui-inventory-right-click-item-actions-ctrl-shift-multi-select"))','.compact_header()\n        .steady_size()\n        .help(aurora_i18n::tr!("ui-inventory-right-click-item-actions-ctrl-shift-multi-select"))')
    edit(p,'let left=if split {(available.x*0.36).max(290.0)} else {available.x};','let left=if split {(available.x*0.38).min(available.x*0.48)} else {available.x};')
    edit(p,'                    crate::ui::twilight_asset_pane::show(ui, p, inv, st, images, &mut actions);','''                    let preview=crate::ui::twilight_workspace_layout::inventory_tabs(ui,p);
                    if preview {
                        crate::ui::twilight_asset_pane::show(ui, p, inv, st, images, &mut actions);
                    } else {
                        crate::ui::twilight_workspace_layout::inventory_slot(ui);
                    }''')
    p=b+'app.rs'
    edit(p,'let dressing_open=self.panels.appearance && self.in_world();','let dressing_open=(self.panels.appearance || (self.panels.inventory && self.settings.twilight_mmo_interface && !ui::twilight_screen::detached(&self.egui_ctx) && !ui::twilight_workspace_layout::inventory_preview(&self.egui_ctx))) && self.in_world();')
    edit(p,'                if self.panels.appearance {\n                    let worn = self.world.outfit_attachment_items();','                let docked_appearance = ui::twilight_workspace_layout::inventory_appearance(&ctx) && !self.rlva_refuses_shortcut(Action::Appearance);\n                if self.panels.appearance || docked_appearance {\n                    let worn = self.world.outfit_attachment_items();')
    edit(p,'                let mut open = self.panels.appearance;\n                self.appearance_ui.fill_previews','                let mut open = self.panels.appearance || docked_appearance;\n                self.appearance_ui.fill_previews')
    edit(p,'                self.panels.appearance = open;\n                self.wearable_favorites_window','                if !docked_appearance { self.panels.appearance = open; }\n                self.wearable_favorites_window')
    # Reuse each native editor body inside the selected item's pane, with its
    # existing load, save, permission checks and unsaved draft state intact.
    p=b+'ui/widgets.rs'
    edit(p,'        if super::twilight_screen::profile_hidden(ctx,self.id) {return None;}','''        if let Some(show)=super::twilight_workspace_layout::item_dock(ctx,self.id) {
            if !show || !*open {return None;}
            return super::twilight_workspace_layout::show_item(ctx,self.id,body);
        }
        if super::twilight_screen::profile_hidden(ctx,self.id) {return None;}''')
    p=b+'app/inventory.rs'
    edit(p,'                if crate::ui::texture_library::catalogue::resource(&self.world.inventory, id).is_some() {','''                if self.settings.twilight_mmo_interface && self.in_world() && matches!(kind,Some(1|7|10|20|21|56)) {
                    self.inventory_ui.selected=Some(id);
                    crate::ui::twilight_workspace_layout::preview_item(&self.egui_ctx,id);
                    crate::ui::twilight_screen::request(&self.egui_ctx,0);
                }
                if crate::ui::texture_library::catalogue::resource(&self.world.inventory, id).is_some() {''')
    p=b+'app/twilight_scripts.rs'
    edit(p,'        if std::mem::take(&mut self.inventory_ui.twilight_asset_workspace) {','''        if std::mem::take(&mut self.inventory_ui.twilight_asset_workspace) {
            self.egui_ctx.data_mut(|d|d.insert_persisted(egui::Id::unique("twilight-inventory-preview-tab"),true));''')
    p=b+'app.rs'
    edit(p,'                if self.camera.mouselook() && !vr_active && !self.twilight_pointer_free() {','''                let twilight_hint_alpha=ui::twilight_workflow_controls::hint_alpha(&ctx,self.camera.mouselook() && !vr_active);
                if self.camera.mouselook() && !vr_active && !self.twilight_pointer_free() {''')
    edit(p,'                    if self.settings.camera.show_mouselook_instructions {','                    if self.settings.camera.show_mouselook_instructions && twilight_hint_alpha>0.0 {')
    edit(p,'let at = egui::pos2(c.x, bottom_top - 16.0);','let at = egui::pos2(c.x, ui::layout::work_area(&ctx).top() + 12.0);')
    edit(p,'painter.text(shadow, egui::Align2::CENTER_BOTTOM, &text, font.clone(), p.navy.gamma_multiply(0.6));','painter.text(shadow, egui::Align2::CENTER_TOP, &text, font.clone(), p.navy.gamma_multiply(0.6*twilight_hint_alpha));')
    edit(p,'p.navy.gamma_multiply(0.6*twilight_hint_alpha));\n                        painter.text(at, egui::Align2::CENTER_BOTTOM, &text, font, p.ink.gamma_multiply(0.6));','p.navy.gamma_multiply(0.6*twilight_hint_alpha));\n                        painter.text(at, egui::Align2::CENTER_TOP, &text, font, p.ink.gamma_multiply(0.6*twilight_hint_alpha));')
    # A manual Places command uses the map's built-in favorites, too.
    p=b+'ui/bars/twilight.rs'
    edit(p,'            action(ui,p,"places",panels,out);','')
    # Single ordinary clicks open the existing full profile; modifiers and drag retain selection semantics.
    p=b+'ui/people/rows.rs'
    edit(p,'        crate::ui::contacts::click_select(sel, anchor, order, id, mods);','''        crate::ui::contacts::click_select(sel, anchor, order, id, mods);
        action.sheet = crate::ui::twilight_workspace_layout::people(ui.ctx()) && !mods.command && !mods.ctrl && !mods.shift;''')
    p=b+'ui/people/nearby.rs'
    edit(p,'pub(super) fn fit_window(ctx: &egui::Context, st: &mut PeopleUi) {','pub(super) fn fit_window(ctx: &egui::Context, st: &mut PeopleUi) {\n    if crate::ui::twilight_screen::handles(ctx,super::WINDOW) {st.sheet_grow=false;st.sheet_grown=0.0;return;}')
    # Fit the real attachment preview rather than letting its minimum widen the whole window.
    p=b+'ui/twilight_equipment.rs';s=read(p)
    a=s.index('    let h = (ui.available_height() - 64.0)');z=s.index('    ui.horizontal_top(|ui| {',a)
    s=s[:a]+'''    let hud_id=egui::Id::unique("twilight-hud-open");
    let hud_open=ui.ctx().data(|d|d.get_temp::<bool>(hud_id)).unwrap_or(false);
    let (side,center,h)=super::twilight_workflow_controls::equipment_size(ui.available_size(),hud_open);
'''+s[z:]
    s=s.replace('    ui.horizontal_top(|ui| {\n        ui.vertical(|ui| {','    ui.horizontal_top(|ui| {\n        ui.spacing_mut().item_spacing.x=8.0;\n        ui.vertical(|ui| {',1)
    s=s.replace('h / 5.0 - 4.0','(h / 5.0 - 4.0).max(1.0)')
    s=s.replace('    ui.collapsing("HUD attachment points", |ui| {','    let hud=ui.collapsing("HUD attachment points", |ui| {')
    s=s.replace('    outfits\n}','    ui.ctx().data_mut(|d|d.insert_temp(hud_id,hud.fully_open()));\n    outfits\n}',1)
    s=s.replace('    let result = draw_inner(ui, p, &data, &mut state);','''    let room=ui.available_size();
    let result=egui::ScrollArea::vertical().id_salt("twilight-appearance-body").auto_shrink([false,false]).show(ui,|ui| {
        ui.set_max_height(room.y);
        draw_inner(ui,p,&data,&mut state)
    }).inner;''')
    # The frame margin must come out of each column width.
    s=s.replace('        ui.set_width(ui.available_width());','        ui.set_width((ui.available_width()-14.0).max(1.0));')
    write(p,s)
    # Guided photo studio: the two common switches stay at the top.
    p=b+'ui/snapshot.rs';s=read(p)
    start=s.index('        section(ui, p, "aspect-ratio-filled"',s.index('    fn settings(')); end=s.index('\n    /// The warning before "Photo quality"',start)
    body=s[start:end]; closing=body.rfind('\n    }');body=body[:closing]
    camera=body.index('        section(ui, p, "camera-filled"');looks=body.index('        let filter = ui.cursor();');file=body.index('        ui.add_space(2.0);\n        widgets::collapsing(ui, p, "photo_file"')
    save=body[:camera];camera_body=body[camera:looks];looks_body=body[looks:file];file_body=body[file:]
    # Remove the old duplicate quality row.
    a=save.index('            row(\n                ui,\n                p,\n                aurora_i18n::tr!("photo-quality"),');z=save.index('            row(',a+20)
    save=save[:a]+save[z:]
    camera_body=camera_body.replace('        ui.add_enabled_ui(!self.pano, |ui| dof_rows(ui, p, &mut s.dof));','''        ui.small(aurora_i18n::tr!("twilight-photo-focus-tip"));
        widgets::collapsing(ui,p,"twilight-focus-details",aurora_i18n::tr!("twilight-photo-focus-details"),false,|ui| {
            ui.add_enabled_ui(!self.pano, |ui| dof_rows(ui, p, &mut s.dof));
        });''')
    new='''        super::twilight_workflow_controls::blur(ui,p,&mut s.dof.enabled,!self.pano);
        super::twilight_workflow_controls::quality(ui,p,&mut s.quality,&mut s.quality_warned,!self.pano);
        widgets::collapsing(ui,p,"twilight-photo-start",aurora_i18n::tr!("twilight-photo-start"),false,|ui| {
            ui.label(aurora_i18n::tr!("twilight-photo-start-tip"));
        });
        widgets::collapsing(ui,p,"twilight-photo-camera",aurora_i18n::tr!("twilight-photo-camera"),true,|ui| {
'''+camera_body+'''        });
        widgets::collapsing(ui,p,"twilight-photo-look",aurora_i18n::tr!("twilight-photo-look"),false,|ui| {
            ui.small(aurora_i18n::tr!("twilight-photo-light-tip"));
            if ui.button(aurora_i18n::tr!("twilight-photo-light-open")).clicked() {out.push(Action::PersonalLighting);}
'''+looks_body+'''        });
        widgets::collapsing(ui,p,"twilight-photo-save",aurora_i18n::tr!("twilight-photo-save"),false,|ui| {
'''+save+file_body+'''        });
    }
'''
    s=s[:start]+new+s[end:]
    s=s.replace('aurora_i18n::tr!("photo-dof-enable"),','aurora_i18n::tr!("twilight-photo-blur"),')
    # F-number and focal length get plain explanations right beside the sliders.
    s=s.replace('        row(ui, p, aurora_i18n::tr!("photo-dof-aperture"), None, |ui| {','        ui.small(aurora_i18n::tr!("twilight-photo-aperture-tip"));\n        row(ui, p, aurora_i18n::tr!("photo-dof-aperture"), None, |ui| {',1)
    s=s.replace('        section(ui, p, "camera-filled", aurora_i18n::tr!("photo-section-camera"));','        section(ui, p, "camera-filled", aurora_i18n::tr!("photo-section-camera"));\n        ui.small(aurora_i18n::tr!("twilight-photo-lens-tip"));',1)
    write(p,s)
    p=b+'ui/phototools.rs';s=read(p)
    s=s.replace('    General,\n}','    General,\n    Looks,\n}',1)
    s=s.replace('const TABS: [Tab; 4] = [Tab::Environment, Tab::Light, Tab::DofGlow, Tab::General];','const TABS: [Tab; 5] = [Tab::DofGlow, Tab::Environment, Tab::Light, Tab::Looks, Tab::General];')
    s=s.replace('Tab::Environment => aurora_i18n::tr!("common-environment"),','Tab::Environment => aurora_i18n::tr!("twilight-tools-sky"),')
    s=s.replace('Tab::Light => aurora_i18n::tr!("common-light"),','Tab::Light => aurora_i18n::tr!("twilight-tools-light"),')
    s=s.replace('Tab::DofGlow => aurora_i18n::tr!("phototools-tab-dof-glow"),','Tab::DofGlow => aurora_i18n::tr!("twilight-tools-focus"),\n            Tab::Looks => aurora_i18n::tr!("twilight-tools-looks"),')
    s=s.replace('Tab::General => aurora_i18n::tr!("common-general"),','Tab::General => aurora_i18n::tr!("twilight-tools-detail"),')
    s=s.replace('Tab::Environment | Tab::Light | Tab::DofGlow | Tab::General','Tab::Environment | Tab::Light | Tab::DofGlow | Tab::General | Tab::Looks')
    s=s.replace('            "general" | "gen" => Tab::General,','            "general" | "gen" => Tab::General,\n            "looks" => Tab::Looks,')
    s=s.replace('        widgets::tabs(ui, p, &mut self.tab, &labels);','''        if env.photo.is_some() {
            out.photo_changed |= super::twilight_workflow_controls::blur(ui,p,&mut settings.snapshot.dof.enabled,!env.director_dof);
            out.photo_changed |= super::twilight_workflow_controls::quality(ui,p,&mut settings.snapshot.quality,&mut settings.snapshot.quality_warned,true);
        } else {
            out.changed |= super::twilight_workflow_controls::blur(ui,p,&mut settings.dof.enabled,!env.director_dof);
            ui.small(aurora_i18n::tr!("twilight-tools-open-photo"));
        }
        ui.horizontal_wrapped(|ui| {for (i,(label,_)) in labels.iter().enumerate() {if ui.selectable_label(self.tab==i,*label).clicked(){self.tab=i;}}});''',1)
    s=s.replace('                    Tab::General => self.general(ui, p, settings, env, out),','''                    Tab::General => self.general(ui, p, settings, env, out),
                    Tab::Looks => {
                        self.rows(ui,p,settings,env,out,aurora_i18n::tr!("phototools-tone-mapping"),PhotoSection::ToneMapping);
                        self.rows(ui,p,settings,env,out,aurora_i18n::tr!("phototools-glow"),PhotoSection::Glow);
                    }''',1)
    s=s.replace('        self.rows(ui, p, settings, env, out, tr!("phototools-tone-mapping"), PhotoSection::ToneMapping);\n        self.rows(ui, p, settings, env, out, tr!("phototools-glow"), PhotoSection::Glow);','')
    s=s.replace('        use aurora_i18n::tr;\n        widgets::collapsing(\n            ui,\n            p,\n            ("phototools", PhotoSection::DepthOfField as u8),','        use aurora_i18n::tr;\n        ui.label(tr!("twilight-photo-focus-tip"));\n        ui.small(tr!("twilight-photo-aperture-tip"));\n        ui.small(tr!("twilight-photo-lens-tip"));\n        widgets::collapsing(\n            ui,\n            p,\n            ("phototools", PhotoSection::DepthOfField as u8),',1)
    for old,new in [('env',1),('light',2),('dof',0),('General',4),('light:photo',2),('dof:photo',0)]:
        import re
        s=re.sub(r'(Tab::parse\("'+re.escape(old)+r'"\), Some\(\()\d',lambda m:m.group(1)+str(new),s)
    write(p,s)
    p=b+'snapshot/quality.rs'
    edit(p,'    boosted(values).write(s);\n    Held {','    boosted(values).write(s);\n    crate::graphics_safety::sanitize_photo(s);\n    Held {')
    edit(p,'        self.boosted = Values::read(s);\n        self.boosted_shadows = s.shadows;','        crate::graphics_safety::sanitize_photo(s);\n        self.boosted = Values::read(s);\n        self.boosted_shadows = s.shadows;')
    texts=json.loads((root/'overlay/workflow_locales.json').read_text())
    for lang,entries in texts.items():
        p=f'crates/aurora-i18n/locales/{lang}.ftl';s=read(p)
        for key,value in entries.items():
            if '\n'+key+' =' in s:raise ValueError(key)
            s+='\n'+key+' = '+value+'\n'
        write(p,s)
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'\n\n### Twilight guided controls\n`ui/twilight_workflow_controls.rs` measures separate menu headings and holds the two photo switches. Photo quality uses the existing memory-fit, restore and hardware gates; blur is independent. Inventory publishes an Appearance rectangle after its right-side tabs. The real Appearance window draws there after Inventory; its native actions retain RLVa and item permissions. A clipped child holds workspace content without changing the window size. Map uses its own Favorites sidebar; no extra Places pane is opened.\n')
    write('TASKS.md',read('TASKS.md')+'\n\n## Twilight menu and workspace usability\n- [x] Twilight-first separated menu headings; Quick preferences in its menu.\n- [x] Guided photo groups, independent blur switch and hardware-gated temporary quality switch.\n- [x] Stable workspace size, centered tabs, Inventory Appearance/Preview side tabs, compact avatar.\n- [x] Ordinary person clicks open native profiles; Map uses its own favorites only.\n- [ ] Human check menu popups, profiles and photos in-world.\n')
