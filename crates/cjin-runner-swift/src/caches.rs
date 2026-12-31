use std::{fs, path::Path, time::SystemTime};

pub(crate) fn caches(dir: &Path) -> Vec<(String, SystemTime)> {
    let mut all: Vec<_> = fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|entry| {
        let name = entry.file_name().into_string().ok()?;
        if !matches!(name.len(), 40 | 64) || !name.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()) {
            return None;
        }
        if !entry.file_type().ok()?.is_dir() { return None; }
        let marker = entry.path().join(".cjin-origin").symlink_metadata().ok()?;
        if !marker.is_file() { return None; }
        Some((name, marker.modified().ok()?))
    }).collect();
    all.sort_by_key(|(_, stamp)| std::cmp::Reverse(*stamp));
    all
}
