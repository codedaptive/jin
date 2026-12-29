use super::real_paths::RealPaths;
use cjin_rows::{pinned, Row, OUT, STAT, WT};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub(super) fn kept(row: &Row, outside: &[PathBuf], top: &Path, real: &RealPaths, tracked: &BTreeSet<String>) -> bool {
    let file = match row.kind.as_str() {
        OUT => PathBuf::from(&row.name),
        WT | STAT => top.join(&row.name),
        _ => return pinned(row, tracked),
    };
    !declared(outside, &file, real) && (pinned(row, tracked) || row.kind == OUT)
}

pub(super) fn declared(outside: &[PathBuf], path: &Path, real: &RealPaths) -> bool {
    if outside.is_empty() {
        return false;
    }
    outside.iter().any(|entry| path.starts_with(entry))
        || real.get(path).is_some_and(|c| outside.iter().any(|entry| c.starts_with(entry)))
}

pub(super) fn resolve(paths: &[PathBuf]) -> Vec<PathBuf> {
    paths.iter().flat_map(|path| real_path(path).into_iter().chain([path.clone()])).collect()
}

pub(super) fn real_path(path: &Path) -> Option<PathBuf> {
    path.ancestors().find_map(|dir| {
        let real = dir.canonicalize().ok()?;
        let rest = path.strip_prefix(dir).ok()?;
        Some(if rest.as_os_str().is_empty() { real } else { real.join(rest) })
    })
}

#[cfg(test)]
#[path = "stored_tests.rs"]
mod stored_tests;
