mod commit_answer;
mod file_states;
mod live_set;
pub use commit_answer::CommitAnswer;
pub use file_states::FileStates;
pub use live_set::LiveSet;

use std::path::PathBuf;

/// The worktree's top folder and the repository's id: the hash of its root commit (the lowest when there are
/// several), so every clone, worktree and workspace on the machine shares one database. The id is None for a
/// repository with no commit yet: it has no store.
#[derive(Debug, Clone)]
pub struct Repo {
    pub top: PathBuf,
    pub id: Option<String>,
}

#[derive(Default, Clone, Debug)]
pub struct Files {
    pub tracked: std::collections::BTreeSet<String>,
    pub visible: std::collections::BTreeSet<String>,
    pub ignored: std::collections::BTreeSet<String>,
}

pub trait Repository {
    fn head(&self, top: &std::path::Path) -> Result<Option<String>, procio::RunFault>;
    fn commit_of(&self, top: &std::path::Path, rev: &str) -> CommitAnswer;
    fn is_ancestor(&self, _top: &std::path::Path, _commit: &str) -> Result<bool, procio::RunFault> {
        Ok(false)
    }
    fn live_set(&self, _top: &std::path::Path) -> Result<Option<LiveSet>, procio::RunFault> {
        Ok(None)
    }
    fn files(&self, top: &std::path::Path) -> Result<Files, procio::RunFault>;
    fn left_out_files(&self, _top: &std::path::Path) -> Result<std::collections::BTreeSet<String>, procio::RunFault> {
        Ok(std::collections::BTreeSet::new())
    }
    fn file_states(&self, top: &std::path::Path) -> Result<FileStates, procio::RunFault>;
    fn file_states_at(&self, top: &std::path::Path, rev: &str) -> Result<FileStates, procio::RunFault>;
    fn blobs(&self, _top: &std::path::Path, _ids: &[String]) -> Result<std::collections::BTreeMap<String, Vec<u8>>, procio::RunFault> {
        Ok(std::collections::BTreeMap::new())
    }
}
