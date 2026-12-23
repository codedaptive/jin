use super::{home::Home, Cargo};
use std::sync::Arc;

impl Cargo<'_> {
    pub(super) fn owner_meta(&self, owner: &str) -> Result<Option<Arc<serde_json::Value>>, String> {
        match self.home_of(owner)? {
            Home::Root => self.workspace_meta(owner).map(Some),
            Home::Built { root, .. } => self.workspace_meta(&root).map(Some),
            Home::Unknown => Ok(None),
        }
    }
}
