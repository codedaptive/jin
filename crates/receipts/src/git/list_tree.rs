use std::path::Path;

use super::{git_command, parse_ls_tree, run_git, TreeEntry};
use crate::entries::EntriesError;

/// Every file, link and gitlink of `rev`'s tree, from the top of the repository whatever folder `repo` is.
pub(crate) fn list_tree(repo: &Path, rev: &str) -> Result<Vec<TreeEntry>, EntriesError> {
    let args = ["ls-tree", "-r", "-z", "--full-tree", "--end-of-options", rev].map(Into::into).to_vec();
    parse_ls_tree(&run_git(&git_command(repo, args))?)
}
