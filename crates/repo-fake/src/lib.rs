//! A repository with a fixed view of one worktree.
use cjin_repo::{Files, Repository};
/// Supplies the given inventory, without consulting Git.
pub struct Fake(pub Files);
impl Repository for Fake {
    fn files(&self, _: &std::path::Path) -> Result<Files, String> {
        Ok(self.0.clone())
    }
}
