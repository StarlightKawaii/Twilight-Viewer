//! Texture-free posed bodies for crowds; no additional particle passes.
use super::*;
impl Scene {
    pub(crate) fn set_twilight_crowd(
        &mut self,
        world: &mut World,
        mist: HashSet<usize>,
        keep: HashSet<usize>,
        frozen: bool,
    ) {
        if self.twilight_club_mist != mist {
            let changed: HashSet<_> = self
                .twilight_club_mist
                .symmetric_difference(&mist)
                .copied()
                .collect();
            // Only a membership change visits worn objects. Their normal
            // sync releases texture/mesh references, or asks for them again.
            let dirty: Vec<_> = world
                .objects
                .iter()
                .filter_map(|(i, o)| {
                    (changed.contains(&i)
                        || (!o.is_avatar()
                            && Self::wearer_avatar(world, i)
                                .is_some_and(|(_, av)| changed.contains(&av))))
                    .then_some(i)
                })
                .collect();
            for i in dirty {
                self.sets.dirty.insert(i);
            }
            self.twilight_club_mist = mist;
        }
        self.twilight_club_keep = keep;
        self.twilight_club_frozen = frozen;
    }
}
