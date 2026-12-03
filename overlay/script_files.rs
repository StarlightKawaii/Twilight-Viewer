//! Local LSL source selection. No code is executed while it is inspected.
use std::path::{Path, PathBuf};
use std::io::Read;

pub(crate) const MAX_FILES: usize = 20_000;
pub(crate) const MAX_SOURCE_BYTES: u64 = 1_048_576;

#[derive(Default)]
pub(crate) struct Scan {
    pub(crate) paths: Vec<PathBuf>,
    pub(crate) errors: Vec<String>,
}

pub(crate) fn scan(paths: Vec<PathBuf>, cancelled: impl Fn() -> bool) -> Scan {
    let mut result = Scan::default();
    let mut pending = paths;
    while let Some(path) = pending.pop() {
        if cancelled() { break; }
        let metadata = match std::fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) => { result.errors.push(format!("{}: {error}", path.display())); continue; }
        };
        // No recursive links, device files or sockets. Local file selection
        // does not authorize reading an arbitrary symlink target.
        if metadata.file_type().is_symlink() { continue; }
        if metadata.is_dir() {
            match std::fs::read_dir(&path) {
                Ok(entries) => for entry in entries {
                    match entry {
                        Ok(entry) => pending.push(entry.path()),
                        Err(error) => result.errors.push(format!("{}: {error}", path.display())),
                    }
                },
                Err(error) => result.errors.push(format!("{}: {error}", path.display())),
            }
        } else if metadata.is_file() && is_script(&path) {
            if result.paths.len() == MAX_FILES {
                result.errors.push(format!("Batch limited to {MAX_FILES} scripts. Select the remaining files separately."));
                break;
            }
            result.paths.push(path);
        }
    }
    result.paths.sort();
    result.paths.dedup();
    result
}

fn is_script(path: &Path) -> bool {
    // AppleDouble files on external drives carry metadata, not LSL source.
    if path.file_name().is_some_and(|name| name.to_string_lossy().starts_with("._")) {
        return false;
    }
    path.extension().is_some_and(|ext| ext.to_string_lossy().eq_ignore_ascii_case("lsl"))
}

pub(crate) fn read_source(path: &Path) -> Result<(String, String), String> {
    let metadata = std::fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !metadata.is_file() || metadata.file_type().is_symlink() || !is_script(path) {
        return Err("Select a regular .lsl source file.".into());
    }
    if metadata.len() > MAX_SOURCE_BYTES { return Err("Source is larger than 1 MiB.".into()); }
    let name = path.file_name().and_then(|s| s.to_str()).ok_or("File name is not UTF-8.")?.to_owned();
    if name.len() > 63 { return Err("File name is longer than SL's inventory name limit; shorten it first.".into()); }
    let mut bytes = Vec::new();
    std::fs::File::open(path).map_err(|e| e.to_string())?.take(MAX_SOURCE_BYTES + 1)
        .read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_SOURCE_BYTES { return Err("Source grew beyond 1 MiB while reading.".into()); }
    let text = String::from_utf8(bytes).map_err(|_| "Save this script with UTF-8 encoding.")?;
    Ok((name, text.strip_prefix('\u{feff}').unwrap_or(&text).to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_same_named_scripts_in_different_folders_and_ignores_other_assets() {
        let root = std::env::temp_dir().join(format!("twilight-scripts-{}", std::process::id()));
        std::fs::create_dir_all(root.join("a")).expect("test folder");
        std::fs::create_dir_all(root.join("b")).expect("test folder");
        std::fs::write(root.join("a/test.lsl"), "\u{feff}default {}").expect("fixture");
        std::fs::write(root.join("b/test.LSL"), "default {}").expect("fixture");
        std::fs::write(root.join("a/skip.png"), "not a script").expect("fixture");
        let sidecar = root.join("a/._metadata.lsl");
        std::fs::write(&sidecar, "metadata is not source").expect("fixture");
        let found = scan(vec![root.clone()], || false);
        assert_eq!(found.paths.len(), 2);
        assert!(read_source(&sidecar).is_err());
        assert!(scan(vec![sidecar], || false).paths.is_empty());
        assert_eq!(read_source(&root.join("a/test.lsl")).expect("UTF-8").1, "default {}");
        let cancelled = scan(vec![root.clone()], || true);
        assert!(cancelled.paths.is_empty());
        std::fs::remove_dir_all(root).expect("remove test folder");
    }
}
