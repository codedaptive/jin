use std::collections::BTreeMap;
use std::path::Path;

use ccvcslib::RevisionEntry;

use super::{tree_contents, EntriesError};
use crate::CoverEntry;

/// The covered entries of `tree`, a commit's listing (gitlinks included), whose paths `wanted` accepts, sorted by
/// path. ccjin's own folders and every `jin.toml` are never entries (spec s4). Only the blobs of the entries kept are
/// read, each once, and none that `known` (blobs already read, by blob id) holds.
pub(crate) fn tree_entries(
    repo: &Path,
    tree: &[RevisionEntry],
    wanted: impl Fn(&str) -> bool,
    known: BTreeMap<String, Vec<u8>>,
) -> Result<Vec<CoverEntry>, EntriesError> {
    let kept: Vec<RevisionEntry> =
        tree.iter().filter(|entry| wanted(&entry.path) && !checks::is_never_covered(&entry.path)).cloned().collect();
    let mut entries = tree_contents(repo, &kept, known)?;
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(entries)
}
