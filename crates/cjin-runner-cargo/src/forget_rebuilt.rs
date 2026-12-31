use super::artifacts::Artifacts;
use std::path::Path;

impl Artifacts {
    pub(super) fn forget_rebuilt(&mut self, workspace: &Path, roots: &[String]) {
        self.files.retain(|_, (_, p)| p.workspace != workspace || !roots.contains(&p.root));
        self.staged.retain(|path, _| self.files.contains_key(path));
    }
}

#[cfg(test)]
#[path = "forget_rebuilt_tests.rs"]
mod tests;
