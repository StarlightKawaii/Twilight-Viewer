//! Age only downloaded texture groups; never follow links or touch user files.
use std::{
    collections::{HashMap, HashSet},
    path::{Component, Path, PathBuf},
    time::{Duration, SystemTime},
};
#[derive(Default)]
pub(super) struct Expired {
    pub files: usize,
    pub bytes: u64,
}
fn old(modified: SystemTime, now: SystemTime, start: SystemTime, days: u32) -> bool {
    days > 0
        && modified < start
        && now
            .duration_since(modified)
            .is_ok_and(|age| age >= Duration::from_secs(u64::from(days) * 86400))
}
fn safe_texture(root: &Path, path: &Path) -> bool {
    let tex = root.join("tex");
    let Ok(relative) = path.strip_prefix(&tex) else {
        return false;
    };
    if !matches!(
        path.extension().and_then(|x| x.to_str()),
        Some("j2c" | "bc7" | "part")
    ) {
        return false;
    }
    let mut at = tex;
    if !std::fs::symlink_metadata(&at).is_ok_and(|m| m.is_dir() && !m.is_symlink()) {
        return false;
    }
    for c in relative.components() {
        let Component::Normal(c) = c else {
            return false;
        };
        if c.to_string_lossy().starts_with("._") {
            return false;
        }
        at.push(c);
        if !std::fs::symlink_metadata(&at).is_ok_and(|m| !m.is_symlink()) {
            return false;
        }
    }
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}
/// Keep all formats of a texture when any format was used recently. Reads
/// refresh mtime; files used since this session began are kept for its life.
pub(super) fn expire(
    root: &Path,
    files: &mut Vec<(PathBuf, u64, SystemTime)>,
    days: u32,
    now: SystemTime,
    start: SystemTime,
) -> Expired {
    if days == 0 {
        return Expired::default();
    }
    let mut groups: HashMap<PathBuf, Vec<usize>> = HashMap::new();
    for (i, (path, _, _)) in files.iter().enumerate() {
        if safe_texture(root, path) {
            groups.entry(path.with_extension("")).or_default().push(i);
        }
    }
    let mut removed = HashSet::new();
    let mut result = Expired::default();
    for indices in groups.values() {
        if !indices.iter().all(|&i| old(files[i].2, now, start, days)) {
            continue;
        }
        // Recheck after the walk: a texture could have been read meanwhile.
        if !indices.iter().all(|&i| {
            safe_texture(root, &files[i].0)
                && std::fs::symlink_metadata(&files[i].0)
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .is_some_and(|t| old(t, now, start, days))
        }) {
            continue;
        }
        for &i in indices {
            if std::fs::remove_file(&files[i].0).is_ok() {
                removed.insert(files[i].0.clone());
                result.files += 1;
                result.bytes += files[i].1;
            }
        }
    }
    files.retain(|(path, _, _)| !removed.contains(path));
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_old_unused_texture_groups_are_removed() {
        let root = std::env::temp_dir().join(format!(
            "twilight-age-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(root.join("tex")).unwrap();
        std::fs::create_dir_all(root.join("inventory")).unwrap();
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        let start = now - Duration::from_secs(1000);
        let stale = now - Duration::from_secs(10 * 86400);
        let recent = now - Duration::from_secs(2 * 86400);
        let mut files = Vec::new();
        for (name, time) in [
            ("tex/old.j2c", stale),
            ("tex/old.bc7", stale),
            ("tex/paired.j2c", stale),
            ("tex/paired.bc7", recent),
            ("tex/hot.j2c", start + Duration::from_secs(1)),
            ("tex/._metadata.j2c", stale),
            ("tex/pending.tmp", stale),
            ("inventory/keep.inv", stale),
        ] {
            let path = root.join(name);
            std::fs::write(&path, b"data").unwrap();
            std::fs::OpenOptions::new()
                .write(true)
                .open(&path)
                .unwrap()
                .set_modified(time)
                .unwrap();
            files.push((path, 4, time));
        }
        assert_eq!(expire(&root, &mut files, 0, now, start).files, 0);
        let expired = expire(&root, &mut files, 7, now, start);
        assert_eq!((expired.files, expired.bytes), (2, 8));
        assert!(!root.join("tex/old.j2c").exists());
        assert!(root.join("tex/paired.j2c").exists());
        assert!(root.join("inventory/keep.inv").exists());
        assert!(root.join("tex/pending.tmp").exists());
        // A very long session still keeps textures read during it.
        assert_eq!(
            expire(
                &root,
                &mut files,
                1,
                now + Duration::from_secs(20 * 86400),
                start
            )
            .files,
            2
        );
        assert!(root.join("tex/hot.j2c").exists());
        #[cfg(unix)]
        {
            let outside = root.join("outside.j2c");
            std::fs::write(&outside, b"safe").unwrap();
            std::fs::OpenOptions::new()
                .write(true)
                .open(&outside)
                .unwrap()
                .set_modified(stale)
                .unwrap();
            let link = root.join("tex/link.j2c");
            std::os::unix::fs::symlink(&outside, &link).unwrap();
            let mut linked = vec![(link, 4, stale)];
            assert_eq!(expire(&root, &mut linked, 1, now, start).files, 0);
            assert!(outside.exists());
        }
        std::fs::remove_dir_all(root).unwrap();
    }
}
