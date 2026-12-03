"""Group travel/social pages and add permission-aware selection previews."""
import json

def function(source, marker):
    start = source.index(marker)
    pos = source.index('{', start)
    level = 1
    end = pos + 1
    while level:
        level += (source[end] == '{') - (source[end] == '}')
        end += 1
    return source[start:end]

def apply(root, read, write, edit):
    b = 'crates/aurora-viewer/src/'
    for target, name in [('ui/twilight_screen.rs','twilight_screen.rs'), ('ui/twilight_workspace_layout.rs','workspace_layout.rs'), ('ui/twilight_asset_pane.rs','asset_pane.rs'), ('twilight_asset_preview.rs','asset_preview.rs')]:
        write(b + target, (root/'overlay'/name).read_text())
    edit(b+'ui/mod.rs', 'pub(crate) mod twilight_screen;', 'pub(crate) mod twilight_screen;\npub(crate) mod twilight_workspace_layout;\npub(crate) mod twilight_asset_pane;')
    edit(b+'main.rs', 'mod twilight_dressing;', 'mod twilight_dressing;\nmod twilight_asset_preview;')
    edit(b+'app.rs', '    twilight_dressing: crate::twilight_dressing::Dressing,', '    twilight_dressing: crate::twilight_dressing::Dressing,\n    twilight_asset_preview: crate::twilight_asset_preview::AssetPreview,')
    edit(b+'app.rs', '            twilight_dressing: Default::default(),', '            twilight_dressing: Default::default(),\n            twilight_asset_preview: Default::default(),')
    edit(b+'app.rs', 'let dressing_open=(self.panels.inventory || self.panels.appearance) && self.in_world();', 'let dressing_open=self.panels.appearance && self.in_world();')
    edit(b+'app.rs', '        self.twilight_scripts_frame();', '''        self.twilight_scripts_frame();
        let assets_open = self.panels.inventory && self.in_world();
        self.twilight_asset_preview.update(&self.world, &mut self.scene, &self.egui_ctx, self.inventory_ui.selected, assets_open);''')
    path = b+'app/twilight_menu.rs'
    overlay = (root/'overlay/main_menu.rs').read_text()
    source = read(path)
    for marker in ['pub(super) fn twilight_select_screen(', 'pub(super) fn twilight_workspace_frame(']:
        source = source.replace(function(source, marker), function(overlay, marker), 1)
    write(path, source)
    edit(b+'ui/widgets.rs', 'return super::twilight_screen::show(ctx,p,open,body);', 'return super::twilight_screen::show(ctx,p,open,self.id,body);')
    edit(b+'ui/appearance.rs', 'impl AppearanceUi {pub(crate) fn twilight_open_outfits(&mut self) {self.twilight_list_mode=true;}}', 'impl AppearanceUi {pub(crate) fn twilight_open_outfits(&mut self) {self.twilight_list_mode=true;} pub(crate) fn twilight_open_preview(&mut self) {self.twilight_list_mode=false;}}')
    path = b+'shape_editor/preview.rs'
    edit(path, 'struct RawMesh {\n    asset: Uuid,', 'struct RawMesh {\n    source: usize,\n    asset: Uuid,')
    edit(path, '                out.meshes.push(RawMesh {\n                    asset: id,', '                out.meshes.push(RawMesh {\n                    source: index,\n                    asset: id,')
    edit(path, '            meshes: vec![RawMesh {\n                asset: id,', '            meshes: vec![RawMesh {\n                source: 0,\n                asset: id,')
    edit(path, '    fn capture(world: &World, mut index: usize) -> Option<Self> {', '    fn capture(world: &World, index: usize) -> Option<Self> { Self::capture_mode(world,index,false) }\n    fn capture_mode(world: &World, mut index: usize, include_hud:bool) -> Option<Self> {')
    edit(path, 'if point.is_some_and(|point| point.hud) {', 'if !include_hud && point.is_some_and(|point| point.hud) {')
    source = read(path)
    start = source.index('// Ordinary prim and sculpt attachments join the mesh/body preview.')
    write(path, source[:start] + (root/'overlay/dressing_prims.rs').read_text() + '\n' + (root/'overlay/inventory_preview_capture.rs').read_text())
    path = b+'ui/inventory.rs'
    edit(path, '    pub twilight_asset_workspace: bool,', '    pub twilight_asset_workspace: bool,\n    pub twilight_local_assets: bool,')
    edit(path, 'if ui.button(if detached {"Combine with Appearance"} else {"Separate Inventory"}).clicked()', 'if ui.button(if detached {aurora_i18n::tr!("twilight-workspace-dock-inventory")} else {aurora_i18n::tr!("twilight-workspace-float-inventory")}).clicked()')
    edit(path, '''                    if crate::ui::twilight_equipment::draw(ui,p) {
                        ctx.data_mut(|d|d.insert_temp(egui::Id::unique("twilight-open-outfits"),true));
                    }''', '''                    crate::ui::twilight_asset_pane::show(ui, p, inv, st, images, &mut actions);''')
    path = b+'app/twilight_scripts.rs'
    edit(path, '''        if std::mem::take(&mut self.inventory_ui.twilight_asset_workspace) {
            self.imports.open(crate::imports::Choice::Local);''', '''        if std::mem::take(&mut self.inventory_ui.twilight_asset_workspace) {
            self.twilight_select_screen(Some(0));
        }
        if std::mem::take(&mut self.inventory_ui.twilight_local_assets) {
            self.imports.open(crate::imports::Choice::Local);''')

    # Only the live People floater is embedded; Conversations' contact panes
    # retain their independent list/sheet behaviour and selection state.
    path = b+'ui/people.rs'
    edit(path, '    pub sheet: Option<Uuid>,', '    pub sheet: Option<Uuid>,\n    pub(crate) twilight_sheet_serial: u64,')
    edit(path, '    let persistent_sheet = c.embedded_contacts && c.contact_sheet_on_click;', '''    if super::twilight_workspace_layout::people(ui.ctx()) && !c.embedded_contacts {
        let (list_rect, _) = super::twilight_workspace_layout::split_people(ui);
        if let Some(rect) = list_rect { list(&mut nearby::list_ui(ui, rect, salt, true), c, data, st, true); }
        if st.sheet.is_some() {
            twilight_detail(ui.ctx(), c.world, st, c.actions);
        }
        return;
    }
    let persistent_sheet = c.embedded_contacts && c.contact_sheet_on_click;''')
    edit(path, '    let mut actions = Vec::new();\n    // (the sheet of a row', '    let aurora = aurora || super::twilight_screen::handles(ctx, WINDOW);\n    let mut actions = Vec::new();\n    // (the sheet of a row')
    edit(path, '''            panels.people_tab = aurora_tabs(ui, p, world, radar, panels.people_tab);
            let mut c = Ctx {''', '''            panels.people_tab = aurora_tabs(ui, p, world, radar, panels.people_tab);
            if super::twilight_workspace_layout::people(ui.ctx()) {
                super::twilight_workspace_layout::set_group_mode(ui.ctx(), panels.people_tab == TAB_GROUPS);
                if panels.people_tab != TAB_GROUPS {
                    let label = aurora_i18n::tr!("twilight-workspace-self", name = world.social.name_in(NameScope::Roster, &world.agent_id));
                    if ui.selectable_label(st.sheet == Some(world.agent_id), label).clicked() {
                        nearby::open_sheet(st, world.agent_id);
                        super::twilight_workspace_layout::select(ui.ctx(), super::twilight_workspace_layout::Detail::Person(world.agent_id), st.twilight_sheet_serial);
                        actions.push(PeopleAction::RosterProfile(world.agent_id));
                    }
                    ui.separator();
                }
            }
            let mut c = Ctx {''')
    write(path, read(path) + '''

fn twilight_detail(ctx: &egui::Context, world: &World, st: &PeopleUi, actions: &mut Vec<PeopleAction>) {
    let Some(id) = st.sheet else { return; };
    let group_mode=ctx.data(|d|d.get_temp::<bool>(egui::Id::unique("twilight-people-groups"))).unwrap_or(false);
    if st.sheet_group != group_mode {return;}
    let detail = if st.sheet_group { super::twilight_workspace_layout::Detail::Group(id) } else { super::twilight_workspace_layout::Detail::Person(id) };
    if !super::twilight_workspace_layout::select(ctx, detail, st.twilight_sheet_serial) { return; }
    if st.sheet_group { super::group_profile::request_open(ctx, id); }
    else if id == world.agent_id || world.social.friends.iter().any(|f|f.id==id) { actions.push(PeopleAction::RosterProfile(id)); }
    else { actions.push(PeopleAction::Profile(id)); }
}
''')
    path = b+'ui/people/nearby.rs'
    edit(path, 'pub(super) fn open_sheet(st: &mut PeopleUi, id: Uuid) {', 'pub(super) fn open_sheet(st: &mut PeopleUi, id: Uuid) {\n    st.twilight_sheet_serial = st.twilight_sheet_serial.wrapping_add(1);')
    edit(path, '''    let body = Rect::from_min_max(ui.cursor().min, ui.max_rect().max);''', '''    if crate::ui::twilight_workspace_layout::people(ui.ctx()) { return crate::ui::twilight_workspace_layout::split_people(ui); }
    let body = Rect::from_min_max(ui.cursor().min, ui.max_rect().max);''')
    edit(path, '''    if let (Some(rect), Some(id)) = (sheet, st.sheet)
        && super::sheet::show(''', '''    if crate::ui::twilight_workspace_layout::people(ui.ctx()) {
        super::twilight_detail(ui.ctx(), world, st, actions);
        return;
    }
    if let (Some(rect), Some(id)) = (sheet, st.sheet)
        && super::sheet::show(''')
    path = b+'ui/group_profile.rs'
    edit(path, '''        if std::mem::take(&mut self.raise) {
            widgets::expand_floater(ctx, WINDOW);''', '''        if std::mem::take(&mut self.raise) {
            super::twilight_workspace_layout::opened_group(ctx, id);
            widgets::expand_floater(ctx, WINDOW);''')
    edit(path, '        let member = c.world.groups.is_member(&id);', '        if super::twilight_workspace_layout::group_hidden(ctx, id) { return; }\n        super::twilight_workspace_layout::publish_group(ctx, id);\n        let member = c.world.groups.is_member(&id);')

    strings = json.loads((root/'overlay/workspace_locales.json').read_text())
    for lang, values in strings.items():
        path = 'crates/aurora-i18n/locales/'+lang+'.ftl'
        write(path, read(path)+'\n# Twilight shared workspaces\n'+'\n'.join(k+' = '+v for k,v in values.items())+'\n')
    write('ARCHITECTURE.md', read('ARCHITECTURE.md')+'''

## Twilight grouped workspaces and inventory preview
`ui/twilight_workspace_layout.rs` stores temporary pane targets and rectangles.
Travel pairs the native map and Places bodies. People keeps native lists,
selection and privacy checks; selected profile/group bodies dock on the right.
Inventory and Appearance are separate tabs. The inventory asset pane follows
selection through a bounded asynchronous preview, with native permission and
RLVa gates. UI selections never wear, rez, upload or export an item.
''')
    write('TASKS.md', read('TASKS.md')+'''

## Twilight grouped workspaces
- [ ] Validate Map/Places, Inventory/Appearance and People/profile/group docking.
- [ ] Validate selected texture/mesh previews, permissions and stale selections.
- [ ] Human verify the new panes and 3D controls in-world.
''')
