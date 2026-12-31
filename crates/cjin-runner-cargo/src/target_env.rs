use super::Cargo;
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn target_env(&self, workspace: &Path) -> Vec<(String, String)> {
        self.slot.lock().unwrap_or_else(|e| e.into_inner()).get(workspace).into_iter()
            .map(|dir| ("CARGO_TARGET_DIR".to_string(), dir.path().display().to_string())).collect()
    }
}
