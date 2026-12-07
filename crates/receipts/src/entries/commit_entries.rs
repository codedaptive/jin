use std::path::Path;

use ccvcslib::{GitVcs, Revision, Vcs};

use super::{is_under, tree_ids, EntriesError};
use crate::CoverEntry;

/// The covered entries as the tree of commit `commit` holds them, sorted by path; nothing is read from the folder, so
/// it gives the same answer in any clone. `commit` is an object id: a name such as `HEAD` is resolved by the caller
/// first, and anything that is not an object id is `EntriesError::Git` before git runs. `under` limits the entries to
/// what its cover items cover (paths or globs, as `checks::cover_item_covers` reads them; `None` is the whole
/// repository); ccjin's own folders and every `jin.toml` are never entries (spec s4). A file or executable file
/// carries its blob id and no bytes (its digest takes only the id), a link its target, and a submodule its commit with
/// nothing uncommitted; only the links' blobs are read (`tree_ids`).
pub fn commit_entries(repo: &Path, commit: &str, under: Option<&[String]>) -> Result<Vec<CoverEntry>, EntriesError> {
    let tree = GitVcs::default().files_at_revision(repo, &Revision(commit.to_owned()))?;
    let read = |ids: &[String]| GitVcs::default().stored_contents(repo, ids).map_err(EntriesError::from);
    tree_ids(&tree, |path| is_under(path, under), &read)
}
