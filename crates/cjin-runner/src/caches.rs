use crate::ORIGIN;
use std::{fs, path::Path, time::SystemTime};

pub fn caches(dir: &Path) -> Vec<(String, SystemTime)> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    let mut found: Vec<_> = entries.flatten().filter_map(|entry| {
        let name = entry.file_name().into_string().ok()?;
        if !matches!(name.len(), 40 | 64) || !name.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f')) {
            return None;
        }
        if !entry.file_type().ok()?.is_dir() {
            return None;
        }
        let marker = fs::symlink_metadata(entry.path().join(ORIGIN)).ok()?;
        marker.is_file().then_some((name, marker.modified().ok()?))
    }).collect();
    found.sort_unstable_by(|a, b| (b.1, &b.0).cmp(&(a.1, &a.0)));
    found
}

#[cfg(test)]
#[path = "caches_tests.rs"]
mod tests;
