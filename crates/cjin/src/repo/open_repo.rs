//! Finding the repository a command runs in.

use super::{git_lines, Repo};
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;

/// The repository of the worktree that holds `dir`. Refused: a folder outside any worktree, a shallow clone
/// (its root commit is not the repository's), and a repository with no commit.
pub fn open_repo(dir: &Path) -> Result<Repo, String> {
    let top = GitVcs::default()
        .working_copy_root(dir)
        .map_err(|e| format!("{} is not in a git worktree ({e}).", dir.display()))?;
    let shallow = git_lines(&top, &["rev-parse", "--is-shallow-repository"])?;
    if shallow.first().map(String::as_str) == Some("true") {
        return Err("Shallow clone: run git fetch --unshallow, then prove.".to_string());
    }
    let roots = git_lines(&top, &["rev-list", "--max-parents=0", "HEAD"])
        .map_err(|e| format!("{e}. Commit once before proving."))?;
    let id = roots.into_iter().min().ok_or("The repository has no commit. Commit once before proving.")?;
    Ok(Repo { top, id })
}
