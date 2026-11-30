//! Twilight's task-based navigation. Stable names, one active group at a time.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Group { Explore, Create, Photo, Connect, Twilight }
pub(crate) const GROUPS: [Group; 5] = [Group::Explore, Group::Create, Group::Photo, Group::Connect, Group::Twilight];
impl Group {
    pub(crate) fn label(self) -> &'static str {
        match self { Self::Explore => "Explore", Self::Create => "Create", Self::Photo => "Photo", Self::Connect => "Connect", Self::Twilight => "Twilight" }
    }
    pub(crate) fn pages(self) -> &'static [&'static str] {
        match self {
            Self::Explore => &["maps", "camera", "controls", "sound", "gamepad", "game-controls", "vr"],
            Self::Create => &["inventory", "build", "avatars"],
            Self::Photo => &["graphics"],
            Self::Connect => &["chat", "media", "privacy", "protections", "rlva"],
            Self::Twilight => &["layout", "appearance", "accessibility", "shortcuts", "commands", "confirmations", "system", "network", "fun"],
        }
    }
}
pub(crate) fn group_for(page: &str) -> Group {
    GROUPS.iter().copied().find(|g| g.pages().contains(&page)).unwrap_or(Group::Twilight)
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn settings_have_one_predictable_home() {
        let mut keys=std::collections::HashSet::new();
        for g in GROUPS { for key in g.pages() { assert!(keys.insert(*key), "duplicate {key}"); } }
        assert_eq!(keys.len(),25);
        assert_eq!(group_for("inventory"),Group::Create);
        assert_eq!(group_for("chat"),Group::Connect);
        assert_eq!(group_for("camera"),Group::Explore);
        assert!(!keys.contains("aurora"));
    }
}
