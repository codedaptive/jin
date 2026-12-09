use std::fs;
use std::io;
use std::path::Path;

use super::unnamed_lists;

/// Removes each list in `check_id`'s folders under `parent` that no receipt file in those folders names
/// (`unnamed_lists`), in that order, and returns how many it removed. It stops at the first removal that fails. A
/// receipt held only in the store, not in the check's directory folders, names no list here; that costs at most the
/// next run's earlier-list comparison, never a wrong answer (spec s7).
pub(super) fn remove_unnamed_lists(parent: &Path, check_id: &str) -> io::Result<usize> {
    let lists = unnamed_lists(parent, check_id);
    for path in &lists {
        fs::remove_file(path)?;
    }
    Ok(lists.len())
}
