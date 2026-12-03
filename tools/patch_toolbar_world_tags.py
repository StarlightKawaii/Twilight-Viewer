"""Centred raised toolbar, compact World menu and head-relative labels."""
from patch_workspace_inventory import function

def apply(root,read,write,edit):
    b='crates/aurora-viewer/src/'
    write(b+'ui/twilight_toolbar_fae.rs',(root/'overlay/toolbar_fae.rs').read_text())
    edit(b+'ui/mod.rs','pub(crate) mod twilight_asset_pane;','pub(crate) mod twilight_asset_pane;\npub(crate) mod twilight_toolbar_fae;')
    # Migrate once; a later deliberate toolbar choice/removal remains respected.
    p=b+'ui/toolbar.rs'
    edit(p,'    pub director_button_migrated: bool,','    pub director_button_migrated: bool,\n    pub twilight_toolbar_migrated: bool,')
    edit(p,'impl ToolbarSettings {','''impl ToolbarSettings {
    pub fn migrate_twilight_toolbar(&mut self)->bool {
        if self.twilight_toolbar_migrated {return false;}
        self.twilight_toolbar_migrated=true;
        self.bottom_style=BarStyle{mode:Some(ButtonMode::IconsWithText),align:Some(Align::Center),sizing:Some(Sizing::Auto)};
        if let Some(buttons)=&mut self.buttons {
            if !buttons.is_empty() {
                let appearance=buttons.iter().position(|b|b.command=="appearance").map(|i|buttons.remove(i)).unwrap_or_else(||ToolButton{icon:"Command_Appearance_Icon".into(),command:"appearance".into(),tooltip:"Appearance".into()});
                let at=buttons.iter().position(|b|b.command=="inventory").map_or(buttons.len(),|i|i+1);
                buttons.insert(at,appearance);
            }
        }
        true
    }
''')
    edit(b+'settings.rs','            changed |= toolbar.migrate_director_button();','            changed |= toolbar.migrate_director_button();\n            changed |= toolbar.migrate_twilight_toolbar();')
    edit(b+'ui/skin.rs','                tb("folder", "inventory", "Inventory"),','                tb("folder", "inventory", "Inventory"),\n                tb("Command_Appearance_Icon", "appearance", "Appearance"),')
    edit(p,'                align: Align::Start,\n                sizing: Sizing::Fill,','                align: Align::Center,\n                sizing: Sizing::Auto,')
    p=b+'ui/bars.rs'
    edit(p,'            size: Vec2::new(width, 22.0),','            size: Vec2::new(width, 32.0),')
    edit(p,'    let bar_height = layout.bottom_bar_height.max(editor_height + 6.0);','    let bar_height = layout.bottom_bar_height.max(editor_height + 6.0).max(40.0);')
    edit(p,'Vec2::new(remaining.max(4.0), 22.0)','Vec2::new(remaining.max(4.0), 32.0)')
    edit(p,'                    .max_height(22.0)','                    .max_height(34.0)')
    edit(p,'    locked: bool,\n) -> egui::Response {\n    let (rect, _) = ui.allocate_exact_size(look.size','    locked: bool,\n    raised: bool,\n) -> egui::Response {\n    let (rect, _) = ui.allocate_exact_size(look.size')
    edit(p,'    let hovered = ready && !locked && resp.hovered();','    let hovered = ready && !locked && (resp.hovered() || resp.has_focus());\n    if raised {super::twilight_toolbar_fae::face(ui,p,rect,hovered,resp.is_pointer_button_down_on() || active,ready && !locked);}')
    edit(p,'            rlva_locked,\n        );','            rlva_locked,\n            row.bar == super::toolbar::Bar::Bottom,\n        );')
    edit(p,'        && let Some(t) = icons.get(icon)\n    {','        && let Some(t) = icons.get(icon).cloned().or_else(||super::icons::global(icon)).or_else(||super::toolbar::command(command).and_then(|c|super::icons::global(c.icon))).or_else(||super::icons::global("circle-filled"))\n    {')
    # Retain native menus, searchable rows, commands and accessibility.
    p=b+'ui/bars/twilight.rs'
    source=read(p)
    source=source.replace('ui.spacing_mut().item_spacing.x=8.0;','ui.spacing_mut().item_spacing.x=2.0;')
    source=source.replace('egui::RichText::new(group.label()).size(14.0)).min_size(Vec2::new(84.0,32.0))','egui::RichText::new(group.label()).size(13.0)).frame(false).min_size(Vec2::new(0.0,24.0))')
    source=source.replace('ui.add_sized([100.0,32.0],egui::Button::new("Quick Prefs"))','ui.add_sized([86.0,24.0],egui::Button::new(aurora_i18n::tr!("twilight-menu-quick-prefs")).frame(false))')
    source=source.replace('group.label(),true','&group.label(),true')
    source=source.replace('        Group::Create => {','''        Group::World => {
            for command in ["aboutland","regioninfo"] {action(ui,p,command,panels,out);}
            menu::separator(ui,p);
            for command in ["myenvironments","landmark_here","teleport_history","regiontracker"] {action(ui,p,command,panels,out);}
            menu::separator(ui,p);
            action(ui,p,"build_land",panels,out);
        }
        Group::Create => {''',1)
    write(p,source)
    p=b+'twilight_navigation.rs'
    source=read(p).replace('Explore, Create, Photo','Explore, World, Create, Photo').replace('GROUPS: [Group; 5]','GROUPS: [Group; 6]').replace('Group::Explore, Group::Create','Group::Explore, Group::World, Group::Create')
    source=source.replace('Self::Explore => "Explore",','Self::World => "World", Self::Explore => "Explore",')
    source=source.replace('            Self::Explore => &[','            Self::World => &[],\n            Self::Explore => &[')
    # Menu headings use translated keys as well as native menu row labels.
    source=source.replace("fn label(self) -> &'static str",'fn label(self) -> String')
    for name in ['Explore','World','Create','Photo','Connect','Twilight']:
        source=source.replace(f'Self::{name} => "{name}"',f'Self::{name} => aurora_i18n::tr!("twilight-menu-{name.lower()}").to_owned()')
    write(p,source)
    # Follow the posed head, as the Legacy Viewer's default head-relative
    # idleCalcNameTagPosition does; no fixed standing-height chain.
    p=b+'scene/mod.rs';source=read(p)
    old=function(source,'    pub fn name_tag_anchor(')
    new='''    pub fn name_tag_anchor(&self, world:&World, id:&Uuid, root:Vec3, now:Instant)->Vec3 {
        let offset=world.objects.index_of_uuid(id)
            .and_then(|idx|Self::object_transform(world,idx,now,0))
            .and_then(|(position,_,_)|self.head_world(world,id,now).map(|head|head-position))
            .filter(|head|head.is_finite()).unwrap_or(Vec3::Z*0.65);
        root+offset+Vec3::Z*0.18
    }'''
    source=source.replace(old,new).replace('/// Stable name tag above the avatar root, also used for click depth.\n    /// Its height includes shape, mesh offsets and translation deformers;\n    /// neither body/head rotations nor animation bobbing move the anchor.','/// Head-relative tag and click depth. Follows seated, small and posed\n    /// avatars, rather than an unrotated standing-height/deformer estimate.')
    write(p,source)
    edit(b+'ui/hud.rs','scene.name_tag_anchor(&o.full_id, pos)','scene.name_tag_anchor(world, &o.full_id, pos, now)')
    edit(b+'ui/hud.rs','let Some(sp) = proj.project_name_tag(pos, head) else {','let Some((sp, _)) = proj.project(head) else {')
    edit(b+'ui/contact_markers.rs','scene.name_tag_anchor(id, entry.position)','scene.name_tag_anchor(world, id, entry.position, now)')
    edit(b+'ui/contact_markers.rs','use glam::{DVec3, Vec3, Vec4};','use glam::{DVec3, Vec3};')
    edit(b+'ui/contact_markers.rs','Vec4::new(root.x / root.w * head.w, head.y, head.z, head.w)','head')
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'\nTwilight toolbar faces reuse the existing cached raster glow on hover/focus.\nThe one-time toolbar migration centres icon/label buttons and inserts Appearance.\nWorld dispatches native land, region/estate and environment actions.\nName tags follow the posed head, including seated and small avatars.\n')

    # Keep native UI tests aligned with the intentional layout default.
    p=b+'ui/toolbar/tests.rs'
    source=read(p).replace('resolve(Bar::Bottom, false).sizing, Sizing::Fill','resolve(Bar::Bottom, false).sizing, Sizing::Auto')
    write(p,source)
