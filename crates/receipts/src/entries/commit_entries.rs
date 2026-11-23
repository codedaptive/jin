use std::path::Path;

use super::EntriesError;
use crate::git::{is_under, list_tree, tree_contents};
use crate::CoverEntry;

/// The covered entries as commit `rev`'s tree holds them, sorted by path; nothing is read from the folder, so it
/// gives the same answer in any clone. `under` limits the entries to what its cover items cover (paths or globs, as
/// `checks::cover_item_covers` reads them; `None` is the whole repository); Tensile's own folders are never entries.
/// A submodule is its commit with nothing uncommitted.
pub fn commit_entries(repo: &Path, rev: &str, under: Option<&[String]>) -> Result<Vec<CoverEntry>, EntriesError> {
    let mut tree = list_tree(repo, rev)?;
    tree.retain(|entry| is_under(&entry.path, under) && !checks::is_never_covered(&entry.path));
    let mut entries = tree_contents(repo, &tree)?;
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(entries)
}
