//! `parse_tracked_entries`: the output of `git ls-files -z -s -t --cached --deleted`, as tracked entries.

use super::kind_of_mode::kind_of_mode;
use super::path_from_bytes::path_from_bytes;
use super::{RevisionEntryKind, TrackedEntry, VcsError, WorkTreeState};
use std::collections::HashMap;

/// Reads NUL-terminated entries, each `<tag> SP <mode> SP <object> SP <stage> TAB <path>`; a last entry without its
/// NUL still counts, and empty entries are dropped. Each path is listed once, at its first occurrence: git prints an
/// unmerged path once per stage (`M`, stages in ascending order) and a deleted one twice (`H`, then `R`). A path's
/// kind is its first entry's, from that entry's mode by `kind_of_mode`. A path's state is LeftOut when any of its
/// entries is `S` (skip-worktree), else Missing when any is `R` (deleted from the working tree), else CheckedOut
/// (`H` or `M`). Failed for the whole output when an entry has a tag other than `H`, `S`, `M` or `R`, no space after
/// the tag, no TAB, a header that is not three non-empty space-separated fields, a mode other than the four
/// `kind_of_mode` names, an empty path, or a path `path_from_bytes` refuses: an answer that cannot be read whole is
/// not given in part.
pub(crate) fn parse_tracked_entries(stdout: &[u8]) -> Result<Vec<TrackedEntry>, VcsError> {
    let mut entries: Vec<TrackedEntry> = Vec::new();
    // Each path's place in `entries`, keyed by its bytes, so a repeat is found without a scan of the whole list.
    let mut place: HashMap<&[u8], usize> = HashMap::new();
    for bytes in stdout.split(|&b| b == 0).filter(|bytes| !bytes.is_empty()) {
        let (state, kind, path) = read_entry(bytes)
            .ok_or_else(|| VcsError::Failed("ls-files gave an entry that cannot be read".into()))?;
        match place.get(path) {
            Some(&at) => entries[at].state = stronger(entries[at].state, state),
            None => {
                place.insert(path, entries.len());
                entries.push(TrackedEntry { path: path_from_bytes(path)?, kind, state });
            }
        }
    }
    Ok(entries)
}

/// One entry's state (from its tag), kind (from its mode) and path bytes; None when it cannot be read.
fn read_entry(bytes: &[u8]) -> Option<(WorkTreeState, RevisionEntryKind, &[u8])> {
    let [tag, b' ', rest @ ..] = bytes else { return None };
    let state = match tag {
        b'H' | b'M' => WorkTreeState::CheckedOut,
        b'S' => WorkTreeState::LeftOut,
        b'R' => WorkTreeState::Missing,
        _ => return None,
    };
    let tab = rest.iter().position(|&b| b == b'\t')?;
    let path = &rest[tab + 1..];
    if path.is_empty() {
        return None;
    }
    let kind = kind_of_mode(std::str::from_utf8(header_mode(&rest[..tab])?).ok()?)?;
    Some((state, kind, path))
}

/// The mode of a `<mode> SP <object> SP <stage>` header; None unless it is three fields, none empty.
fn header_mode(header: &[u8]) -> Option<&[u8]> {
    let [mode, object, stage] = header.split(|&b| b == b' ').collect::<Vec<_>>()[..] else { return None };
    (!mode.is_empty() && !object.is_empty() && !stage.is_empty()).then_some(mode)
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
