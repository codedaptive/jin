//! A repository with a fixed view of one worktree and its revisions.
use cjin_repo::{FileStates, Files, Repository};
use std::collections::BTreeMap;
/// Supplies the given inventory, file states and the file states of each named revision, without consulting Git.
pub struct Fake(pub Files, pub FileStates, pub BTreeMap<String, FileStates>);
impl Repository for Fake {
    fn files(&self, _: &std::path::Path) -> Result<Files, String> {
        Ok(self.0.clone())
    }
    fn file_states(&self, _: &std::path::Path) -> Result<FileStates, String> {
        Ok(self.1.clone())
    }
    fn file_states_at(&self, _: &std::path::Path, rev: &str) -> Result<FileStates, String> {
        self.2.get(rev).cloned().ok_or_else(|| format!("{rev} is not a revision here."))
    }
}
