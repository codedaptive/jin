//! `parse_tracked_entries`: the output of `git ls-files -z -t --cached --deleted`, as tracked entries.

use super::path_from_bytes::path_from_bytes;
use super::{TrackedEntry, VcsError, WorkTreeState};
use std::collections::HashMap;

/// Reads NUL-terminated entries, each a tag byte, a space and the path; a last entry without its NUL still counts,
/// and empty entries are dropped. Each path is listed once, at its first occurrence: git prints an unmerged path
/// once per stage (`M`) and a deleted one twice (`H`, then `R`). A path's state is LeftOut when any of its entries
/// is `S` (skip-worktree), else Missing when any is `R` (deleted from the working tree), else CheckedOut (`H` or
/// `M`). Failed for the whole output when an entry has a tag other than `H`, `S`, `M` or `R`, is not a tag, a space
/// and a non-empty path, or names a path `path_from_bytes` refuses: an answer that cannot be read whole is not
/// given in part.
pub(crate) fn parse_tracked_entries(stdout: &[u8]) -> Result<Vec<TrackedEntry>, VcsError> {
    let mut entries: Vec<TrackedEntry> = Vec::new();
    // Each path's place in `entries`, keyed by its bytes, so a repeat is found without a scan of the whole list.
    let mut place: HashMap<&[u8], usize> = HashMap::new();
    for entry in stdout.split(|&b| b == 0).filter(|entry| !entry.is_empty()) {
        let (state, path) = match entry {
            [b'H' | b'M', b' ', path @ ..] if !path.is_empty() => (WorkTreeState::CheckedOut, path),
            [b'S', b' ', path @ ..] if !path.is_empty() => (WorkTreeState::LeftOut, path),
            [b'R', b' ', path @ ..] if !path.is_empty() => (WorkTreeState::Missing, path),
            _ => return Err(VcsError::Failed("ls-files gave an entry that cannot be read".to_string())),
        };
        match place.get(path) {
            Some(&at) => entries[at].state = stronger(entries[at].state, state),
            None => {
                place.insert(path, entries.len());
                entries.push(TrackedEntry { path: path_from_bytes(path)?, state });
            }
        }
    }
    Ok(entries)
}

/// The state that wins when one path has entries in two: left out over missing over checked out.
fn stronger(a: WorkTreeState, b: WorkTreeState) -> WorkTreeState {
    use WorkTreeState::{CheckedOut, LeftOut, Missing};
    match (a, b) {
        (LeftOut, _) | (_, LeftOut) => LeftOut,
        (Missing, _) | (_, Missing) => Missing,
        (CheckedOut, CheckedOut) => CheckedOut,
    }
}
