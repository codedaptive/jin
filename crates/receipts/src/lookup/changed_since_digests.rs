use std::collections::BTreeMap;

use checks::is_never_covered;

use crate::cover::{is_covered_path, CoverRules};
use crate::receipt::Receipt;

use super::{ChangeKind, FileChange};

/// The covered files whose entry digest (`digests`, path to digest as `file_digests` gives them) differs from the
/// receipt's record of them, sorted by path: added, removed or modified. `digests` may hold paths `rules` do not
/// cover; they count as absent. What no check covers (`is_never_covered`: ccjin's own folders and every `jin.toml`,
/// spec s4) is never reported, even where a receipt's record names it. `receipt` must carry its covered files (a
/// whole receipt, or one built from `receipt_files`): a receipt from the store's index or a `ReceiptHead` has none,
/// and every covered file would read as added.
pub fn changed_since_digests(
    receipt: &Receipt,
    digests: &BTreeMap<String, String>,
    rules: &CoverRules,
) -> Vec<FileChange> {
    let then = &receipt.code.files;
    let mut changes: Vec<FileChange> = then
        .iter()
        .filter(|(path, _)| !is_never_covered(path))
        .filter_map(|(path, digest)| {
            let change = match digests.get(path).filter(|_| is_covered_path(path, rules)) {
                None => ChangeKind::Removed,
                Some(current) if current != digest => ChangeKind::Modified,
                Some(_) => return None,
            };
            Some(FileChange { path: path.clone(), change })
        })
        .collect();
    changes.extend(
        digests
            .keys()
            .filter(|path| is_covered_path(path, rules) && !then.contains_key(*path))
            .map(|path| FileChange { path: path.clone(), change: ChangeKind::Added }),
    );
    changes.sort_by(|a, b| a.path.cmp(&b.path));
    changes
}
