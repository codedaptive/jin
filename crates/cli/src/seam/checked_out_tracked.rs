//! checked_out_tracked: the tracked files of a folder that it has checked out, by its absent-paths listing.
use super::checked_out_paths::checked_out_paths;
use super::tracked_paths::tracked_paths;
use ccvcslib::TrackedEntry;
use runners::Absence;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// The UTF-8 paths of `entries` (ccvcslib's `tracked_entries`), in their order, that `absent`
/// (`runners::absent_paths`) does not name, left out or deleted. A skip-worktree entry the listing does not name is
/// checked out. When the listing failed, those of `checked_out_paths`, which reads the work-tree state instead.
pub(crate) fn checked_out_tracked(entries: &[TrackedEntry], absent: &Result<Vec<(String, Absence)>, String>) -> Vec<String> {
    let paths: Vec<PathBuf> = match absent {
        Ok(listing) => {
            let named: HashSet<&Path> = listing.iter().map(|(path, _)| Path::new(path)).collect();
            entries.iter().filter(|entry| !named.contains(entry.path.as_path())).map(|entry| entry.path.clone()).collect()
        }
        Err(_) => checked_out_paths(entries),
    };
    tracked_paths(paths).0
}
