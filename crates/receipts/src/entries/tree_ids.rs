use std::collections::{BTreeMap, BTreeSet};

use ccvcslib::{RevisionEntry, RevisionEntryKind};

use super::{content_from_tree, EntriesError, ReadBlobs};
use crate::CoverEntry;

/// The most link blob ids asked of `read` at once: it caps how many link targets one git answer holds, while keeping
/// the git calls few for a tree holding many links.
const LINK_BATCH: usize = 64;

/// The covered entries of `tree`, a commit's listing (gitlinks included), whose paths `wanted` accepts, sorted by
/// path. ccjin's own folders and every `jin.toml` are never entries (spec s4). A file or executable file carries the
/// tree's blob id and no bytes (its digest takes only the id, the same as when its bytes are held); a gitlink carries
/// its commit. Only the kept links' blobs are read, as their targets: each distinct blob id once, in sorted order, at
/// most `LINK_BATCH` ids per `read` call, and no call when no link is kept. An error from `read` passes through.
pub(crate) fn tree_ids(
    tree: &[RevisionEntry],
    wanted: impl Fn(&str) -> bool,
    read: &ReadBlobs<'_>,
) -> Result<Vec<CoverEntry>, EntriesError> {
    let mut kept: Vec<&RevisionEntry> =
        tree.iter().filter(|entry| wanted(&entry.path) && !checks::is_never_covered(&entry.path)).collect();
    kept.sort_by(|a, b| a.path.cmp(&b.path));
    let link_ids: BTreeSet<&str> =
        kept.iter().filter(|entry| entry.kind() == RevisionEntryKind::Link).map(|entry| entry.id.as_str()).collect();
    let link_ids: Vec<String> = link_ids.into_iter().map(str::to_owned).collect();
    let mut targets: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for batch in link_ids.chunks(LINK_BATCH) {
        targets.extend(batch.iter().cloned().zip(read(batch)?));
    }
    kept.into_iter()
        .map(|entry| {
            let blob = match entry.kind() {
                RevisionEntryKind::File | RevisionEntryKind::ExecutableFile => Some(Vec::new()),
                RevisionEntryKind::Link => targets.get(&entry.id).cloned(),
                RevisionEntryKind::NestedRepository | RevisionEntryKind::Folder => None,
            };
            Ok(CoverEntry { path: entry.path.clone(), content: content_from_tree(entry, blob)? })
        })
        .collect()
}
