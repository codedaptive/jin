//! `parse_index_entries`: the output of `git ls-files -z -t --cached --deleted`, as index entries.

use std::collections::HashMap;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

use crate::index_entry::IndexEntry;
use crate::work_tree_state::WorkTreeState;

/// Reads NUL-terminated entries, each a tag byte, a space and the path; a last entry without its NUL still counts,
/// and empty entries are dropped. Each path is listed once, at its first occurrence: git prints an unmerged path
/// once per stage (`M`) and a deleted one twice (`H`, then `R`). A path's state is `SkipWorktree` when any of its
/// entries is `S`, else `Missing` when any is `R` (deleted from the work tree), else `CheckedOut` (`H` or `M`).
/// `None` for the whole output when an entry has a tag other than `H`, `S`, `M` or `R`, or is not a tag, a space and
/// a non-empty path: an answer that cannot be read whole is not given in part.
pub(crate) fn parse_index_entries(stdout: &[u8]) -> Option<Vec<IndexEntry>> {
    let mut entries: Vec<IndexEntry> = Vec::new();
    // Each path's place in `entries`, keyed by its bytes, so a repeat is found without a scan of the whole list.
    let mut place: HashMap<&[u8], usize> = HashMap::new();
    for entry in stdout.split(|&b| b == 0).filter(|entry| !entry.is_empty()) {
        let (state, path) = match entry {
            [b'H' | b'M', b' ', path @ ..] if !path.is_empty() => (WorkTreeState::CheckedOut, path),
            [b'S', b' ', path @ ..] if !path.is_empty() => (WorkTreeState::SkipWorktree, path),
            [b'R', b' ', path @ ..] if !path.is_empty() => (WorkTreeState::Missing, path),
            _ => return None,
        };
        match place.get(path) {
            Some(&at) => entries[at].state = stronger(entries[at].state, state),
            None => {
                place.insert(path, entries.len());
                entries.push(IndexEntry { path: PathBuf::from(OsString::from_vec(path.to_vec())), state });
            }
        }
    }
    Some(entries)
}

/// The state that wins when one path has entries in two: skip-worktree over missing over checked out.
fn stronger(a: WorkTreeState, b: WorkTreeState) -> WorkTreeState {
    use WorkTreeState::{CheckedOut, Missing, SkipWorktree};
    match (a, b) {
        (SkipWorktree, _) | (_, SkipWorktree) => SkipWorktree,
        (Missing, _) | (_, Missing) => Missing,
        (CheckedOut, CheckedOut) => CheckedOut,
    }
}
