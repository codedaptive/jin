use super::{home::Home, Cargo};
use std::sync::Arc;

impl Cargo<'_> {
    pub(super) fn owner_meta(&self, owner: &str) -> Result<Option<Arc<serde_json::Value>>, cjin_runner::StepFault> {
        if self.store.read_only {
            return Ok(None);
        }
        let root = match self.home_of(owner)? {
            Home::Root => owner.to_owned(),
            Home::Built { root, .. } => root,
            Home::Unknown => return Ok(None),
        };
        self.workspace_meta(&root).inspect_err(|_| self.carry_meta_fault(&root, owner)).map(Some)
    }
}
