use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

pub(crate) const IDLE: Duration = Duration::from_secs(24 * 3600);

pub(crate) fn doomed_work(
    folders: &[(PathBuf, SystemTime)],
    keep: &Path,
    now: SystemTime,
    limit: usize,
    mut remove: impl FnMut(&Path) -> bool,
) {
    let mut remaining = folders.len();
    let mut candidates: Vec<_> = folders.iter()
        .filter(|(path, _)| path != keep)
        .map(|(path, used)| (*used, path))
        .collect();
    candidates.sort_unstable();
    for (used, path) in candidates {
        if remaining <= limit && now.duration_since(used).unwrap_or_default() <= IDLE {
            break;
        }
        if remove(path) {
            remaining -= 1;
        }
    }
}

#[cfg(test)]
#[path = "doomed_work_tests.rs"]
mod tests;
