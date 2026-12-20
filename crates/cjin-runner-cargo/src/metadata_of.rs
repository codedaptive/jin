use super::Cargo;
use serde_json::Value;
use std::path::Path;
use std::sync::Arc;

impl Cargo<'_> {
    pub(super) fn metadata_of(&self, workspace: &Path) -> Result<Arc<Value>, String> {
        if let Some(meta) = self.metadata.lock().unwrap_or_else(|e| e.into_inner()).get(workspace) {
            return Ok(meta.clone());
        }
        let manifest = workspace.join("Cargo.toml");
        let host = super::cargo_graph::host_triple();
        let text = super::run_cargo::run_cargo(
            &["metadata", "--format-version", "1", "--filter-platform", &host, "--manifest-path", &manifest.to_string_lossy()],
            self.ctx.evaluator.top(),
            &self.target_env(workspace),
            "listing-timeout",
        )?;
        let meta: Arc<Value> = Arc::new(serde_json::from_str(&text).map_err(|e| format!("4:cargo metadata: {e}"))?);
        self.metadata.lock().unwrap_or_else(|e| e.into_inner()).insert(workspace.to_path_buf(), meta.clone());
        Ok(meta)
    }
}
