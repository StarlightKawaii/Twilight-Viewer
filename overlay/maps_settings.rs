//! Map settings, grouped together for Twilight.
use super::super::cx::{Cx,field};
pub fn page(cx:&mut Cx) {
    cx.group("World map",|cx| {
        cx.toggle("People","Show people on the world map.",&field!(maps.world_people));
        cx.toggle("Landmarks and favorite places","Show your landmarks and starred favorite places.",&field!(maps.world_landmarks));
        cx.toggle("Events","Show events on the world map.",&field!(maps.world_events));
        cx.toggle("Land for sale","Show land sale markers.",&field!(maps.world_land_for_sale));
        cx.toggle("Double-click to teleport","Only teleport when normal region and viewer permissions allow it.",&field!(maps.world_double_click_tp));
        cx.toggle("Grid coordinates","Show region coordinates.",&field!(maps.world_grid_coords));
    });
    cx.group("Mini map",|cx| {
        cx.toggle("Rotate with my view","Keep the direction you face at the top.",&field!(maps.mini_rotate));
        cx.toggle("Objects","Show nearby objects.",&field!(maps.mini_objects));
        cx.toggle("Property lines","Show parcel borders.",&field!(maps.mini_property_lines));
        cx.slider("Opacity","How solid the mini map looks.",&field!(minimap_opacity),0.2..=1.0,"");
    });
}
