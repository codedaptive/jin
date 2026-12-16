//! An open repository.
mod file_states;
pub use file_states::FileStates;

use std::path::PathBuf;

/// The worktree's top folder and the repository's id: the hash of its root commit (the lowest when there are
/// several), so every clone, worktree and workspace on the machine shares one database.
#[derive(Debug, Clone)]
pub struct Repo {
    pub top: PathBuf,
    pub id: String,
}

/// The paths known to Git and the additional files a new build can see.
#[derive(Default, Clone, Debug)]
pub struct Files {
    pub tracked: std::collections::BTreeSet<String>,
    pub visible: std::collections::BTreeSet<String>,
}
/// A worktree's file inventory.
pub trait Repository {
    /// Includes untracked files in visible paths unless ignored. Paths use forward slashes.
    fn files(&self, top: &std::path::Path) -> Result<Files, String>;
    /// Every file git sees in the worktree at `top` with its state, from git's index plus the worktree's edits
    /// (`FileStates`).
    fn file_states(&self, top: &std::path::Path) -> Result<FileStates, String>;
    /// Every file of revision `rev` in the repository at `top`, with its state as `file_states` writes it. Err when
    /// `rev` is not a revision there.
    fn file_states_at(&self, top: &std::path::Path, rev: &str) -> Result<FileStates, String>;
    /// The bytes git stores under each blob id of `ids` in the repository at `top` (a state's id, without its `+x`,
    /// `@` or `/` mark), all asked at once; an id the repository holds no blob for, or every id when it cannot be
    /// asked, is left out.
    fn blobs(&self, _top: &std::path::Path, _ids: &[String]) -> std::collections::BTreeMap<String, Vec<u8>> {
        std::collections::BTreeMap::new()
    }
}
