use std::collections::BTreeMap;
use std::path::Path;

use ccvcslib::{GitVcs, Revision, Vcs};

use super::{is_under, tree_entries, EntriesError};
use crate::CoverEntry;

/// The covered entries as the tree of commit `commit` holds them, sorted by path; nothing is read from the folder, so
/// it gives the same answer in any clone. `commit` is an object id: a name such as `HEAD` is resolved by the caller
/// first, and anything that is not an object id is `EntriesError::Git` before git runs. `under` limits the entries to
/// what its cover items cover (paths or globs, as `checks::cover_item_covers` reads them; `None` is the whole
/// repository); ccjin's own folders and every `jin.toml` are never entries (spec s4). A submodule is its commit with
/// nothing uncommitted.
pub fn commit_entries(repo: &Path, commit: &str, under: Option<&[String]>) -> Result<Vec<CoverEntry>, EntriesError> {
    let tree = GitVcs::default().files_at_revision(repo, &Revision(commit.to_owned()))?;
    tree_entries(repo, &tree, |path| is_under(path, under), BTreeMap::new())
}
