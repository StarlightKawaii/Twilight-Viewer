//! Pure session state for local controls. No grid, window, asset or account access.

#[path = "first_person_eye.rs"]
mod first_person_eye;

#[derive(Default)]
pub(crate) struct TwilightInput {
    pub(crate) texture_watch: crate::performance_alerts::TextureWatch,
    pub(crate) fae_alert: Option<(crate::performance_alerts::Kind, std::time::Instant)>,
    pub(crate) crowd: crate::crowd_policy::CrowdAuto,
    pub(crate) eyes: first_person_eye::EyeSmoother,
    arrived: bool,
    pub(crate) shift_run: bool,
    pub(crate) hud_pointer_down: bool,
    pub(crate) acoustic_closed: bool,
    motion_skip: u8,
    pub(crate) demo_expected_view: Option<(f32, f32)>,
    pub(crate) chat_requested: bool,
    pub(crate) pointer_menu: bool,
    /// Screen position where a first-person world right press began.
    pub(crate) right_menu_at: Option<(f32, f32)>,
    pub(crate) pointer_unlocked: bool,
    ui_paused: bool,
    pub(crate) main_menu: bool,
    pub(crate) settings_from_menu: bool,
    pub(crate) workspace: Option<u8>,
    pub(crate) outfits_open: bool,
    pub(crate) quick_prefs: bool,
    pub(crate) quick_dirty: bool,
    pub(crate) demo_chat_paused: bool,
    pub(crate) layout_placed: bool,
    pub(crate) return_from_build: bool,
    pub(crate) demo_action_done: bool,
}

impl TwilightInput {
    pub(crate) fn lateral_keys_strafe(
        mmo: bool,
        first_person: bool,
        shift: bool,
        legacy_strafe: bool,
    ) -> bool {
        if mmo {
            first_person
        } else {
            shift != legacy_strafe
        }
    }
    pub(crate) fn cancel_right_menu(&mut self, blocked: bool) {
        if blocked {
            self.right_menu_at = None;
        }
    }
    pub(crate) fn context_pointer_busy(&self, menu_open: bool, pick_pending: bool) -> bool {
        menu_open || pick_pending || self.right_menu_at.is_some()
    }
    /// A menu owns the pointer only until the last menu/window closes.
    /// Return true on a transition so movement is stopped just once.
    pub(crate) fn follow_ui(&mut self, active: bool) -> bool {
        if active == self.ui_paused {
            return false;
        }
        self.ui_paused = active;
        if !active {
            self.pointer_unlocked = false;
        }
        true
    }
    /// Returns a transition only: holding a modifier must not spam the grid.
    pub(crate) fn hold_run(&mut self, held: bool, allowed: bool) -> Option<bool> {
        let next = held && allowed;
        if next == self.shift_run {
            return None;
        }
        self.shift_run = next;
        Some(next)
    }

    /// Discard the cursor warp and one queued sample when capture changes.
    /// This is event based, so low frame rates cannot expire the guard early.
    pub(crate) fn pointer_transition(&mut self) {
        self.motion_skip = 2;
    }

    pub(crate) fn accept_pointer_motion(&mut self, captured: bool, free: bool) -> bool {
        if !captured || free {
            return false;
        }
        if self.motion_skip > 0 {
            self.motion_skip -= 1;
            return false;
        }
        true
    }

    /// A user who releases the pointer keeps it, even when focus returns.
    pub(crate) fn arrival(&mut self, world: bool, ready: bool) -> bool {
        if !world {
            *self = Self::default();
            return false;
        }
        if self.arrived || !ready {
            return false;
        }
        self.arrived = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::TwilightInput;

    #[test]
    fn mmo_left_and_right_turn_in_third_person_even_while_running() {
        for shift in [false, true] {
            for legacy in [false, true] {
                assert!(!TwilightInput::lateral_keys_strafe(
                    true, false, shift, legacy
                ));
                assert!(TwilightInput::lateral_keys_strafe(
                    true, true, shift, legacy
                ));
            }
        }
    }

    #[test]
    fn legacy_arrow_preferences_and_shift_keep_their_original_routing() {
        for first in [false, true] {
            for shift in [false, true] {
                for legacy in [false, true] {
                    assert_eq!(
                        TwilightInput::lateral_keys_strafe(false, first, shift, legacy),
                        shift != legacy
                    );
                }
            }
        }
    }

    #[test]
    fn last_window_close_resumes_look_but_plain_escape_stays_free() {
        let mut input = TwilightInput::default();
        input.pointer_unlocked = true;
        assert!(!input.follow_ui(false));
        assert!(input.pointer_unlocked);
        assert!(input.follow_ui(true));
        assert!(!input.follow_ui(true)); // second window still open
        assert!(input.follow_ui(false));
        assert!(!input.pointer_unlocked);
        assert!(!input.follow_ui(false));
    }

    #[test]
    fn waits_for_focus_and_never_recaptures_after_escape() {
        let mut input = TwilightInput::default();
        assert!(!input.arrival(false, true));
        assert!(!input.arrival(true, false));
        assert!(input.arrival(true, true));
        assert!(!input.arrival(true, true));
        assert!(!input.arrival(true, false));
        assert!(!input.arrival(true, true));
    }

    #[test]
    fn logout_clears_the_previous_sessions_pending_build_return() {
        let mut input = TwilightInput {
            arrived: true,
            return_from_build: true,
            demo_action_done: true,
            ..Default::default()
        };
        assert!(!input.arrival(false, false));
        assert!(!input.return_from_build);
        assert!(!input.demo_action_done);
        assert!(input.arrival(true, true));
    }

    #[test]
    fn held_shift_releases_for_typing_focus_loss_and_key_up() {
        let mut input = TwilightInput::default();
        assert_eq!(input.hold_run(false, true), None);
        assert_eq!(input.hold_run(true, true), Some(true));
        assert_eq!(input.hold_run(true, true), None);
        assert_eq!(input.hold_run(true, false), Some(false));
        assert!(!input.shift_run);
        assert_eq!(input.hold_run(false, false), None);
        assert_eq!(input.hold_run(true, true), Some(true));
        assert_eq!(input.hold_run(false, true), Some(false));
    }

    #[test]
    fn free_cursor_and_recapture_warp_never_become_camera_motion() {
        let mut input = TwilightInput::default();
        input.pointer_transition();
        assert!(!input.accept_pointer_motion(false, true));
        assert!(!input.accept_pointer_motion(false, false));
        assert!(!input.accept_pointer_motion(true, true));
        assert!(!input.accept_pointer_motion(true, false));
        assert!(!input.accept_pointer_motion(true, false));
        assert!(input.accept_pointer_motion(true, false));
        assert!(input.accept_pointer_motion(true, false));
        input.pointer_transition();
        assert!(!input.accept_pointer_motion(true, false));
    }
}
