use super::Cargo;
use std::path::{Path, PathBuf};

impl Cargo<'_> {
    pub(super) fn pend_cache(&self, workspace: &Path, target: PathBuf) {
        self.pending.lock().unwrap_or_else(|e| e.into_inner()).insert((workspace.to_owned(), target));
    }
}
