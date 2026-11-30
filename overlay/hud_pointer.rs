//! HUD pointer gestures shared with the ordinary third-person click path.
//! Derived from Aurora's LLToolPie-compatible HUD handling; GPL-3.0-or-later.
use super::*;
use super::script_clicks::Gun;

impl App {
    /// A free pointer belongs to a HUD before a weapon's captured controls.
    /// A miss keeps the original mouselook/world behavior.
    pub(super) fn mouselook_press(&mut self) {
        let free_pointer = self.settings.twilight_mmo_interface
            && (self.alt_cursor.free() || self.twilight_pointer_free());
        if free_pointer && self.hud_pointer_press(true) {
            return;
        }
        let gun = Gun::of(self.world.script_controls.left_button_grabbed(true));
        self.script_click_down(gun.bits());
        if gun == Gun::Grab {
            self.click(click_pick::Click::Gun { at_cursor: self.alt_cursor.free() });
        }
    }

    /// Consume the complete HUD gesture, even when a restriction blocks it.
    /// Alt releases the first-person pointer; it is not a HUD camera gesture.
    pub(super) fn hud_pointer_press(&mut self, free_mouselook: bool) -> bool {
        if !self.huds_shown() {
            return false;
        }
        let alt = self.alt && !free_mouselook;
        if self.hud_drag_requested()
            && let Some(idx) = self.scene.hud_move_pick(&self.world, self.cursor_pos)
            && !(alt && self.world.hud_move_locked(idx))
        {
            self.left_down = true;
            self.media.unfocus();
            self.hud_drag = self.scene.lists.hud_view.and_then(|view| {
                crate::build::hud_drag::HudDrag::start(&self.world, idx, view, self.cursor_pos)
            });
            return true;
        }
        let Some((idx, point, ray)) = self.scene.hud_click_pick(&self.world, self.cursor_pos) else {
            return false;
        };
        self.left_down = true;
        self.twilight_input.hud_pointer_down = free_mouselook;
        self.media.build_mode = self.build.open;
        if !(alt || self.ctrl || self.build.open) {
            let mods = self.hud_media_modifiers(true);
            let distance = (point - ray.0).dot(ray.1);
            if self.media.on_click(
                &self.world, &self.scene, ray, Some(distance), &self.settings.media,
                mods, true, Some(idx), &self.interactions.props,
            ) {
                return true;
            }
            if let Some(target) = crate::interaction::target(&self.world, idx, &self.interactions.props) {
                // The normal dispatcher enforces RLVa touch and action limits.
                self.activate_object_action(target, idx, point, Some(ray));
            }
        }
        true
    }

    pub(super) fn hud_media_modifiers(&self, hud: bool) -> aurora_media::Modifiers {
        let pointer_alt = hud && (self.twilight_input.hud_pointer_down
            || self.settings.twilight_mmo_interface && self.camera.mouselook()
                && (self.alt_cursor.free() || self.twilight_pointer_free()));
        aurora_media::Modifiers {
            control: self.ctrl,
            alt: self.alt && !pointer_alt,
            shift: self.shift,
            command: self.command,
        }
    }

    pub(super) fn hud_pointer_release(&mut self) {
        // Keep the gesture's modifiers if Alt is released before mouse-up.
        let mods = self.hud_media_modifiers(self.twilight_input.hud_pointer_down);
        self.media.on_release(mods);
        self.twilight_input.hud_pointer_down = false;
    }
}
