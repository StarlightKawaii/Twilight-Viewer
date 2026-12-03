//! Bounded metadata lookups. Object properties remain the native viewer's data.
use aurora_net::build::ObjectProps;
use std::{
    collections::{HashMap, HashSet},
    time::{Duration, Instant},
};
use uuid::Uuid;

pub(crate) fn preferred<'a>(
    props: impl IntoIterator<Item = &'a ObjectProps>,
) -> Option<&'a ObjectProps> {
    props.into_iter().max_by_key(|p| {
        (
            p.full,
            !p.creator_id.is_nil(),
            !p.name.is_empty(),
            !p.owner_id.is_nil(),
        )
    })
}

#[derive(Clone, Default)]
pub(crate) struct Requests {
    sent: HashMap<Uuid, Instant>,
    forced: HashSet<Uuid>,
}
impl Requests {
    pub(crate) fn prune(&mut self, active: &HashSet<Uuid>) {
        self.sent.retain(|id, _| active.contains(id));
        self.forced.retain(|id| active.contains(id));
    }
    pub(crate) fn force(&mut self, ids: impl IntoIterator<Item = Uuid>) {
        self.forced.extend(ids);
    }
    pub(crate) fn is_forced(&self, id: &Uuid) -> bool {
        self.forced.contains(id)
    }
    pub(crate) fn schedule(
        &mut self,
        ids: impl IntoIterator<Item = Uuid>,
        now: Instant,
        limit: usize,
    ) -> Vec<Uuid> {
        let unique: HashSet<_> = ids.into_iter().collect();
        let mut due: Vec<_> = unique
            .into_iter()
            .filter(|id| {
                self.forced.contains(id)
                    || self.sent.get(id).is_none_or(|at| {
                        now.saturating_duration_since(*at) >= Duration::from_secs(30)
                    })
            })
            .collect();
        // New objects precede retries, so a missing reply cannot starve later rows.
        due.sort_unstable_by_key(|id| (!self.forced.contains(id), self.sent.get(id).copied(), *id));
        due.truncate(limit.min(8));
        for id in &due {
            self.sent.insert(*id, now);
            self.forced.remove(id);
        }
        due
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Scan {
    next: usize,
}
impl Scan {
    pub(crate) fn step(&mut self, total: usize) -> Option<usize> {
        if total == 0 {
            self.next = 0;
            return None;
        }
        let index = self.next % total;
        self.next = if index + 1 < total { index + 1 } else { 0 };
        Some(index)
    }
}
