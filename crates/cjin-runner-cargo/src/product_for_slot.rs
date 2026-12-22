use super::Cargo;
use std::path::{Path, PathBuf};

impl Cargo<'_> {
    pub(super) fn product_for_slot(&self, target: &Path) -> Option<PathBuf> {
        let slots = self.slot.lock().unwrap_or_else(|e| e.into_inner());
        let (workspace, _) = slots.iter().find(|(_, dir)| dir.as_path() == target)?;
        self.product_target.lock().unwrap_or_else(|e| e.into_inner()).get(workspace).cloned()
    }
}
