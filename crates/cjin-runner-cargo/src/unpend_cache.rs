use super::Cargo;
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn unpend_cache(&self, workspace: &Path) -> bool {
        let mut pending = self.pending.lock().unwrap_or_else(|e| e.into_inner());
        let before = pending.len();
        pending.retain(|(pending, _)| pending != workspace);
        pending.len() < before
    }
}
