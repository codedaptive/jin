mod commit_answer;
mod file_states;
mod live_set;
pub use commit_answer::CommitAnswer;
pub use file_states::FileStates;
pub use live_set::LiveSet;

use std::path::PathBuf;

/// The worktree's top folder and the repository's id: the hash of its root commit (the lowest when there are
/// several), so every clone, worktree and workspace on the machine shares one database.
#[derive(Debug, Clone)]
pub struct Repo {
    pub top: PathBuf,
    pub id: String,
}

#[derive(Default, Clone, Debug)]
pub struct Files {
    pub tracked: std::collections::BTreeSet<String>,
    pub visible: std::collections::BTreeSet<String>,
    pub ignored: std::collections::BTreeSet<String>,
}

pub trait Repository {
    fn head(&self, _top: &std::path::Path) -> Result<Option<String>, String> {
        Ok(None)
    }
    fn commit_of(&self, top: &std::path::Path, rev: &str) -> CommitAnswer;
    fn is_ancestor(&self, _top: &std::path::Path, _commit: &str) -> Result<bool, String> {
        Ok(false)
    }
    fn live_set(&self, _top: &std::path::Path) -> Result<Option<LiveSet>, String> {
        Ok(None)
    }
    fn files(&self, top: &std::path::Path) -> Result<Files, String>;
    fn left_out_files(&self, _top: &std::path::Path) -> Result<std::collections::BTreeSet<String>, String> {
        Ok(std::collections::BTreeSet::new())
    }
    fn file_states(&self, top: &std::path::Path) -> Result<FileStates, String>;
    fn file_states_at(&self, top: &std::path::Path, rev: &str) -> Result<FileStates, String>;
    fn blobs(&self, _top: &std::path::Path, _ids: &[String]) -> Result<std::collections::BTreeMap<String, Vec<u8>>, String> {
        Ok(std::collections::BTreeMap::new())
    }
}
