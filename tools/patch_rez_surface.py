"""Use an exact CPU triangle hit instead of repeating a physics-only ray."""
import re

def apply(root,read,write,edit):
    b='crates/aurora-viewer/src/'
    p='crates/aurora-net/src/inventory/rez.rs'
    edit(p,'    pub target: Uuid,','''    pub target: Uuid,
    /// A confirmed rendered triangle hit. Keep its exact position when
    /// the simulator physics hull differs from the visible mesh.
    pub surface_intersection: bool,''')
    edit(p,'bypass_raycast: u8::from(land),','bypass_raycast: u8::from(land || self.surface_intersection),')
    edit(p,'ray_end: if land { self.ray_end } else { self.ray_end * 2.0 - self.ray_start },','ray_end: if land || self.surface_intersection { self.ray_end } else { self.ray_end * 2.0 - self.ray_start },')
    edit(p,'                ray_end_is_intersection: false,','                ray_end_is_intersection: self.surface_intersection,')
    # Every explicit constructor chooses whether it owns an exact picked hit.
    paths=[p,b+'app/inventory_drag.rs',b+'build/deep_perms.rs',b+'build/save_to_contents_tests.rs',b+'scene/picking.rs']
    for path in paths:
        s=read(path)
        s=re.sub(r'(RezInventory \{\n)([ \t]+)(?=(?:handle|group|item|ray_start|target|notecard)(?:[:,]))',r'\1\2surface_intersection: false,\n\2',s)
        if path.endswith('app/inventory_drag.rs'):
            s=s.replace('surface_intersection: false,','surface_intersection: target.is_some(),',3)
            s=s.replace('group: world.group_for_rez(under_land),','group: world.group_for_rez_at(under_land, handle, point-offset),')
        write(path,s)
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

Twilight inventory surface rezzing follows `LLToolDragAndDrop::dropObject`
(Linden Research, LGPL 2.1, Firestorm_7.2.5 `lltooldraganddrop.cpp`).
Deliberate difference: `Scene::inventory_surface` already intersects rendered
triangles on the CPU. Those confirmed surface drops use the protocol's known
intersection/bypass-raycast fields with the exact destination, avoiding a
second physics-hull trace beyond a mesh floor. This bypasses only ray tracing;
server parcel/group, inventory permissions, RLVa and no-copy rules remain.
Unknown-placement/native helper requests keep the legacy server trace.
The destination parcel selects the rez group; unknown parcels keep the active
group, never a different parcel's group. No automatic retry of a rez is added.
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
