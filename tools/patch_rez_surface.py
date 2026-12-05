"""Match Firestorm inventory placement while keeping Twilight's drag picking."""


def apply(root,read,write,edit):
    b='crates/aurora-viewer/src/'
    p=b+'app/inventory_drag.rs'
    line='group: world.group_for_rez(under_land),'
    source=read(p)
    if source.count(line)!=3:
        raise ValueError('Unexpected inventory rez group initialization')
    write(p,source.replace(line,'group: world.group_for_rez_at(under_land, handle, point - offset),'))
    # Rezzing onto a neighbouring parcel must not silently substitute the
    # group of the land the avatar happens to be standing on.
    p=b+'world/groups.rs'
    edit(p,'    pub fn group_for_rez(&self, under_land: bool) -> Uuid {','''    pub fn group_for_rez_at(&self,under_land:bool,handle:aurora_net::RegionHandle,local:glam::Vec3)->Uuid {
        self.known_parcel_at(handle,local,None).filter(|_|under_land)
            .map(|p|p.group_id).filter(|id|!id.is_nil() && self.groups.is_member(id))
            .unwrap_or(self.groups.active)
    }
    pub fn group_for_rez(&self, under_land: bool) -> Uuid {''')
    write('ARCHITECTURE.md',read('ARCHITECTURE.md')+'''

Twilight inventory rezzing uses the placement ray from Firestorm's
`LLToolDragAndDrop::dropObject` (Linden Research, LGPL 2.1). The viewer picks
a world surface. Terrain uses that point directly. For mesh and prim drops,
the simulator traces the picked object using a ray extended beyond the hit.
The destination parcel selects the rez group. Unknown parcels keep the active
group. Parcel permissions, inventory permissions, RLVa and no-copy behavior
still apply.
''')

    edit(b+'app/inventory_drag.rs','                    group_id,\n                    ..Default::default()','                    group_id,\n                    bitmap: vec![255; 512],\n                    ..Default::default()')

    # Unlike a touch, a rez drag follows the visible texels of a HUD.
    edit(b+'scene/hud.rs','    /// Press target and depth for HUD media and object actions.', '''    /// A visible HUD under an inventory drag. Transparent texels let the
    /// drag reach a world surface, while opaque HUD buttons intercept it.
    pub fn hud_inventory_pick(&self, world: &World, cursor: (f32, f32)) -> Option<(usize, Vec3, (Vec3, Vec3))> {
        self.hud_pick_impl(world, cursor, false, false, picking::FacePick::Inventory)
    }

    /// Press target and depth for HUD media and object actions.''')
    edit(b+'app/inventory_drag.rs','scene.hud_pick(world, pointer, false).is_some()', 'scene.hud_inventory_pick(world, pointer).is_some()')
    edit(b+'scene/picking.rs', '''        for (idx, g) in self.pick_objects(among) {
            if g.hud || g.rigged {
                continue;
            }
            let t = if g.is_avatar {''', '''        for (idx, g) in self.pick_objects(among) {
            // First-person body rendering can put our own attachments
            // in front of the camera. They are not placement surfaces.
            let own_body_in_first_person =
                self.first_person.is_some() && self.agent_idx.is_some() && g.avatar(idx) == self.agent_idx;
            if g.hud || g.rigged || own_body_in_first_person {
                continue;
            }
            let t = if g.is_avatar {''')
