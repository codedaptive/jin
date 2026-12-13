//! An open repository.

use std::path::PathBuf;

/// The worktree's top folder and the repository's id: the hash of its root commit (the lowest when there are
/// several), so every clone, worktree and workspace on the machine shares one database.
#[derive(Debug, Clone)]
pub struct Repo {
    pub top: PathBuf,
    pub id: String,
}
