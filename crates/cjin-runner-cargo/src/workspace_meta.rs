use super::Cargo;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The workspace root of the package at `root`: the highest folder from the package up to the worktree's top whose
/// `Cargo.toml` has a `[workspace]` table, else the package itself.
pub(super) fn workspace_of(runner: &Cargo, root: &str) -> PathBuf {
    let mut found = runner.ctx.evaluator.top().join(root);
    let mut dir = Some(runner.ctx.evaluator.top().join(root));
    while let Some(d) = dir {
        if std::fs::read_to_string(d.join("Cargo.toml")).is_ok_and(|t| t.lines().any(|l| l.trim() == "[workspace]")) {
            found = d.clone();
        }
        if d == runner.ctx.evaluator.top() {
            break;
        }
        dir = d.parent().map(Path::to_path_buf);
    }
    found
}

impl Cargo<'_> {
    pub fn workspace_meta(&self, root: &str) -> Result<Arc<Value>, String> {
        let workspace = workspace_of(self, root);
        if let Some(meta) = self.metadata.lock().unwrap_or_else(|e| e.into_inner()).get(&workspace) {
            return Ok(meta.clone());
        }
        let manifest = workspace.join("Cargo.toml");
        let host = self.host_triple("listing-timeout")?;
        let manifest = manifest.to_string_lossy();
        let mut args = vec!["metadata", "--format-version", "1", "--filter-platform", &host, "--manifest-path", &manifest];
        let locked = self.locked(&workspace);
        if self.store.read_only || locked {
            args.push("--locked");
        }
        let top = self.ctx.evaluator.top();
        let lock = workspace.join("Cargo.lock");
        let absent = !locked && !lock.exists();
        let result = super::run_cargo::run_cargo(&args, top, &self.target_env(&workspace), "listing-timeout");
        if absent && lock.is_file() {
            let path = cjin_cases::normal_path(&lock.strip_prefix(top).unwrap_or(&lock).to_string_lossy());
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
                "cargo: Cargo wrote {path}, which git does not track; this run used the versions it chose."
            ));
        }
        let meta = Arc::new(super::metadata_fault::metadata_fault(
            &format!("cargo {}", args.join(" ")),
            result.map_err(|e| super::lock_stale::lock_stale(locked, &e).unwrap_or(e)),
        )?);
        self.metadata.lock().unwrap_or_else(|e| e.into_inner()).insert(workspace, meta.clone());
        Ok(meta)
    }
}
