//! Session quarantine and factual evidence. Never infer malicious intent.
use std::{
    collections::{HashSet, VecDeque},
    sync::{Mutex, OnceLock},
    time::SystemTime,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Kind {
    Texture,
    Mesh,
}
#[derive(Clone, Debug)]
pub(crate) struct Flag {
    pub kind: Kind,
    pub id: u128,
    pub at: SystemTime,
    pub reason: String,
}
#[derive(Default)]
struct State {
    blocked: HashSet<(Kind, u128)>,
    order: VecDeque<(Kind, u128)>,
    flags: VecDeque<Flag>,
}
static REVISION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub(crate) fn revision() -> u64 {
    REVISION.load(std::sync::atomic::Ordering::Relaxed)
}
fn state() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(State::default()))
}
pub(crate) fn blocked(kind: Kind, id: u128) -> bool {
    state()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .blocked
        .contains(&(kind, id))
}
pub(crate) fn flag(kind: Kind, id: u128, reason: impl Into<String>) {
    let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
    if s.blocked.insert((kind, id)) {
        s.order.push_back((kind, id));
        if s.order.len() > 4096 {
            if let Some(old) = s.order.pop_front() {
                s.blocked.remove(&old);
            }
        }
        REVISION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if s.flags.len() >= 100 {
            s.flags.pop_front();
        }
        s.flags.push_back(Flag {
            kind,
            id,
            at: SystemTime::now(),
            reason: reason.into(),
        });
    }
}
pub(crate) fn flags() -> Vec<Flag> {
    state()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .flags
        .iter()
        .cloned()
        .collect()
}
/// Prevent extreme single-asset requests before staging or allocation.
pub(crate) fn mesh_reason(vertices: u64, indices: u64, valid: bool) -> Option<&'static str> {
    if !valid {
        Some("Mesh contains invalid bounds, vertices or indices")
    } else if vertices > 1_048_576 || indices > 6_291_456 {
        Some(
            "Mesh exceeds the local per-asset GPU safety ceiling (1,048,576 vertices or 2,097,152 triangles)",
        )
    } else {
        None
    }
}
pub(crate) fn texture_reason(
    width: u32,
    height: u32,
    bytes: u64,
    levels: usize,
) -> Option<&'static str> {
    if width == 0
        || height == 0
        || width > 4096
        || height > 4096
        || bytes > 128 * 1024 * 1024
        || levels > 16
    {
        Some(
            "Texture upload exceeds the local GPU safety ceiling (4096 pixels per side, 128 MiB, 16 levels), or has zero size",
        )
    } else {
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normal_assets_are_not_flagged_for_a_slow_frame() {
        assert!(mesh_reason(65536, 196608, true).is_none());
        assert!(texture_reason(2048, 2048, 24 * 1024 * 1024, 12).is_none());
    }
    #[test]
    fn invalid_or_extreme_assets_fail_before_gpu_upload() {
        assert!(mesh_reason(10, 30, false).is_some());
        assert!(mesh_reason(2_000_000, 3, true).is_some());
        assert!(texture_reason(8192, 8192, 1, 1).is_some());
    }
    #[test]
    fn quarantine_is_immediate_deduplicated_and_has_evidence() {
        let id = u128::MAX - 32;
        flag(Kind::Mesh, id, "test refusal");
        flag(Kind::Mesh, id, "duplicate");
        assert!(blocked(Kind::Mesh, id));
        let f: Vec<_> = flags().into_iter().filter(|f| f.id == id).collect();
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].reason, "test refusal");
    }
}
