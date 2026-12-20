use super::Cargo;

impl Cargo<'_> {
    pub(super) fn hold_target(&self, root: &str, meta: std::sync::Arc<serde_json::Value>) -> Result<std::sync::Arc<serde_json::Value>, String> {
        let workspace = super::workspace_meta::workspace_of(self, root);
        let mut outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        let mut slots = self.slot.lock().unwrap_or_else(|e| e.into_inner());
        let dir = super::work_folder::work_folder(self.ctx.state, self.ctx.evaluator.top(), &workspace);
        outputs.reserve(&dir)?;
        let mut held = (*meta).clone();
        held["target_directory"] = serde_json::Value::from(dir.to_string_lossy().as_ref());
        let held = std::sync::Arc::new(held);
        self.metadata.lock().unwrap_or_else(|e| e.into_inner()).insert(workspace.clone(), held.clone());
        slots.insert(workspace, dir);
        Ok(held)
    }
}
