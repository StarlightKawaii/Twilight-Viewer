//! The complete first-person right-click gesture, using the normal world menu.
use super::*;

impl App {
    pub(super) fn first_person_right_button(&mut self, pressed: bool, over_ui: bool) -> bool {
        let active =
            self.settings.twilight_mmo_interface && self.camera.mouselook() && self.in_world();
        if !pressed {
            if let Some(at) = self.twilight_input.right_menu_at.take() {
                self.right_drag = false;
                if active && self.context_menu.is_none() {
                    // The camera has stayed still since the press. Use that
                    // position even if native cursor events moved it meanwhile.
                    let current = self.cursor_pos;
                    self.cursor_pos = at;
                    self.open_context_menu();
                    self.cursor_pos = current;
                }
                return true;
            }
            if active {
                self.end_mouselook_zoom();
                self.right_drag = false;
                return true;
            }
            return false;
        }
        if !active {
            return false;
        }
        self.right_drag = false;
        // egui already received these events. Let its attachment rows, menus
        // and other controls own the click; never also start a world gesture.
        if over_ui || self.context_menu.is_some() {
            self.twilight_input.right_menu_at = None;
            return true;
        }
        let free = self.alt_cursor.free() || self.twilight_pointer_free();
        let at = if free {
            self.cursor_pos
        } else if let Some(g) = &self.gfx {
            let size = g.window.inner_size();
            (size.width as f32 / 2.0, size.height as f32 / 2.0)
        } else {
            return true;
        };
        self.twilight_stop_held_movement();
        self.twilight_input.right_menu_at = Some(at);
        // Keep the pointer free through press, release and the asynchronous
        // pick. The usual menu lifecycle captures it again after dismissal.
        self.twilight_input.pointer_menu = true;
        self.set_mouselook_grab(false);
        true
    }
}
