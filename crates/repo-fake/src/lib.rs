//! A repository with a fixed view of one worktree.
use cjin_repo::{FileStates, Files, Repository};
/// Supplies the given inventory and file states, without consulting Git.
pub struct Fake(pub Files, pub FileStates);
impl Repository for Fake {
    fn files(&self, _: &std::path::Path) -> Result<Files, String> {
        Ok(self.0.clone())
    }
    fn file_states(&self, _: &std::path::Path) -> Result<FileStates, String> {
        Ok(self.1.clone())
    }
}
