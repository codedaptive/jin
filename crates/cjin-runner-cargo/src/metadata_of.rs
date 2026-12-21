use super::{metadata_args::metadata_args, Cargo};
use serde_json::Value;
use std::path::Path;
use std::sync::Arc;

impl Cargo<'_> {
    pub(super) fn metadata_of(&self, workspace: &Path, end: Option<std::time::Instant>) -> Result<Arc<Value>, String> {
        if let Some(meta) = self.metadata.lock().unwrap_or_else(|e| e.into_inner()).get(workspace) {
            return Ok(meta.clone());
        }
        let top = self.ctx.evaluator.top();
        let locked = self.locked(workspace);
        let args = metadata_args(&workspace.join("Cargo.toml").to_string_lossy(), &super::cargo_graph::host_triple(end), locked);
        let lock = workspace.join("Cargo.lock");
        let absent = !locked && !lock.exists();
        let result = super::run_cargo::run_cargo(
            &args.iter().map(String::as_str).collect::<Vec<_>>(), top, &self.target_env(workspace), "listing-timeout", end,
        );
        if !locked && lock.is_file() {
            let path = cjin_cases::normal_path(&lock.strip_prefix(top).unwrap_or(&lock).to_string_lossy());
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(if absent {
                format!("cargo: Cargo wrote {path}, which git does not track; this run used the versions it chose.")
            } else {
                format!("cargo: git does not track {path}, so Cargo ran without --locked and may update it; this run used the versions it holds.")
            });
        }
        let text = result?;
        let meta: Arc<Value> = Arc::new(serde_json::from_str(&text).map_err(|e| format!("4:cargo metadata: {e}"))?);
        self.metadata.lock().unwrap_or_else(|e| e.into_inner()).insert(workspace.to_path_buf(), meta.clone());
        Ok(meta)
    }
}
