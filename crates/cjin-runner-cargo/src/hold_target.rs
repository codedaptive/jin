use super::Cargo;
use cjin_runner::{sweep_dead, RunFolder};
use std::collections::hash_map::Entry;

impl Cargo<'_> {
    pub(super) fn hold_target(&self, root: &str, meta: std::sync::Arc<serde_json::Value>) -> Result<std::sync::Arc<serde_json::Value>, cjin_runner::StepFault> {
        let workspace = self.workspace_of(root)?;
        let mut outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        let mut slots = self.slot.lock().unwrap_or_else(|e| e.into_inner());
        let parent = self.ctx.state.join("cargo-work");
        if slots.is_empty() {
            sweep_dead(&parent, "");
        }
        let dir = match slots.entry(workspace.clone()) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(RunFolder::make(&parent, "").map_err(|e| {
                let met = std::time::Instant::now();
                cjin_runner::MetFault { fault: cjin_cases::ToolFault::internal(), cause: format!("{}: {e}", parent.display()), met }
            })?),
        }.path();
        outputs.locks.entry(dir.canonicalize().map_err(|e| cjin_runner::MetFault {
            met: std::time::Instant::now(), fault: cjin_cases::ToolFault::internal(), cause: format!("{}: {e}", dir.display()),
        })?).or_default();
        if let Some(target) = meta["target_directory"].as_str() {
            self.product_target.lock().unwrap_or_else(|e| e.into_inner())
                .entry(workspace.clone()).or_insert_with(|| target.into());
        }
        let mut held = (*meta).clone();
        held["target_directory"] = serde_json::Value::from(dir.to_string_lossy().as_ref());
        let held = std::sync::Arc::new(held);
        self.metadata.lock().unwrap_or_else(|e| e.into_inner()).insert(workspace, held.clone());
        Ok(held)
    }
}
