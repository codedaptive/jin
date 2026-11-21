//! `sealed_refusal`: why a sealed run cannot be made from a folder's entries, if it cannot.

use receipts::{CoverEntry, EntryContent};

/// The reason a sealed run cannot be made from `entries` (spec s8), taken from the first submodule in path order:
/// one with changes not yet committed must be saved first; a clean one cannot be copied yet, as the copy writes out
/// files and links only. `None` when there is no submodule.
pub(crate) fn sealed_refusal(entries: &[CoverEntry]) -> Option<String> {
    entries
        .iter()
        .filter_map(|entry| match &entry.content {
            EntryContent::Submodule { uncommitted, .. } => Some((&entry.path, uncommitted.is_empty())),
            _ => None,
        })
        .min_by(|a, b| a.0.cmp(b.0))
        .map(|(path, clean)| match clean {
            false => format!("the submodule {path} has changes not yet committed: save them first"),
            true => format!("a sealed run cannot copy the submodule {path} yet"),
        })
}
