use checks::is_never_covered;

use crate::cover::{file_digests, CoverEntry, CoverRules};
use crate::receipt::Receipt;

use super::{ChangeKind, FileChange};

/// The covered files that differ from the receipt's record of them, sorted by path: added, removed or modified.
/// What no check covers (`is_never_covered`: ccjin's own folders and every `jin.toml`, spec s4) is never reported, even
/// where a receipt's record names it.
pub fn changed_since(receipt: &Receipt, entries: &[CoverEntry], rules: &CoverRules) -> Vec<FileChange> {
    let now = file_digests(entries, rules);
    let then = &receipt.code.files;
    let mut changes: Vec<FileChange> = then
        .iter()
        .filter(|(path, _)| !is_never_covered(path))
        .filter_map(|(path, digest)| {
            let change = match now.get(path) {
                None => ChangeKind::Removed,
                Some(current) if current != digest => ChangeKind::Modified,
                Some(_) => return None,
            };
            Some(FileChange { path: path.clone(), change })
        })
        .collect();
    changes.extend(
        now.into_keys()
            .filter(|path| !then.contains_key(path))
            .map(|path| FileChange { path, change: ChangeKind::Added }),
    );
    changes.sort_by(|a, b| a.path.cmp(&b.path));
    changes
}
