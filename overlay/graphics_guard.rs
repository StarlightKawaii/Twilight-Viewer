//! Settings entry-point guard; ordinary presets cannot bypass device limits.
use super::*;
impl App {
    pub(super) fn twilight_graphics_guard(&mut self) {
        if crate::graphics_safety::sanitize(&mut self.settings) {
            self.snapshots.settings_changed = true;
            self.settings.save();
            self.world.notifications.push(
                crate::world::notifications::Kind::Info,
                aurora_i18n::tr!("twilight-graphics-limited-title"),
                aurora_i18n::tr!("twilight-graphics-adjusted-body"),
                crate::world::notifications::Data::None,
            );
        }
    }
}
