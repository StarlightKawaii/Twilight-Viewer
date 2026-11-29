//! Pure session state for local controls. No grid, window, asset or account access.

#[derive(Default)]
pub(crate) struct TwilightInput {
    arrived: bool,
    pub(crate) chat_requested: bool,
    pub(crate) pointer_menu: bool,
    pub(crate) pointer_unlocked: bool,
    pub(crate) layout_placed: bool,
    pub(crate) return_from_build: bool,
    pub(crate) demo_action_done: bool,
}

impl TwilightInput {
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
        let mut input = TwilightInput { arrived: true, return_from_build: true, demo_action_done: true, ..Default::default() };
        assert!(!input.arrival(false, false));
        assert!(!input.return_from_build);
        assert!(!input.demo_action_done);
        assert!(input.arrival(true, true));
    }
}
