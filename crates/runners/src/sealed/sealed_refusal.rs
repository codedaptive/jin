//! `sealed_refusal`: why a sealed run cannot be made from a folder's entries, if it cannot.

use std::collections::BTreeMap;

use receipts::{CoverEntry, EntryContent};

/// The reason a sealed run cannot be made from `entries` (spec s8): the first `EntryContent::Submodule` in path order
/// with changes not yet committed must be saved first, as the copy writes a repository out at its commit and so
/// would lose them. It is named a submodule when `gitlinks` (the declared submodules, by path) holds its path, else a
/// nested repository. `None` when no such entry has changes; clean ones are copied.
pub(crate) fn sealed_refusal(entries: &[CoverEntry], gitlinks: &BTreeMap<String, String>) -> Option<String> {
    let path = entries
        .iter()
        .filter_map(|entry| match &entry.content {
            EntryContent::Submodule { uncommitted, .. } if !uncommitted.is_empty() => Some(&entry.path),
            _ => None,
        })
        .min()?;
    let kind = if gitlinks.contains_key(path) { "submodule" } else { "nested repository" };
    Some(format!("the {kind} {path} has changes not yet committed: save them first"))
}
