use super::Cargo;
use cjin_runner::{RunFault, StepFault};
use serde_json::Value;
use std::sync::Arc;

impl Cargo<'_> {
    pub fn workspace_meta(&self, root: &str) -> Result<Arc<Value>, StepFault> {
        let workspace = self.workspace_of(root)?;
        if let Some(meta) = self.metadata.lock().unwrap_or_else(|e| e.into_inner()).get(&workspace) {
            return Ok(meta.clone());
        }
        let manifest = self.ctx.evaluator.top().join(root).join("Cargo.toml");
        let host = self.root_host(root, "listing-timeout")?;
        let manifest = manifest.to_string_lossy();
        let mut args = vec!["metadata", "--format-version", "1", "--filter-platform", &host, "--manifest-path", &manifest];
        let locked = self.locked(&workspace);
        if self.store.read_only || locked {
            args.push("--locked");
        }
        let top = self.ctx.evaluator.top();
        let lock = workspace.join("Cargo.lock");
        let absent = !locked && !lock.exists();
        let result = super::run_cargo::run_cargo(&args, top, &self.target_env(&workspace), "listing-timeout",
            &self.bound_faults, &super::fault_key::fault_key(&workspace));
        let seen = std::time::Instant::now();
        let ended = std::time::SystemTime::now();
        if absent && lock.is_file() {
            let path = cjin_cases::normal_path(&lock.strip_prefix(top).unwrap_or(&lock).to_string_lossy());
            self.notes.lock().unwrap_or_else(|e| e.into_inner()).insert(format!(
                "cargo: Cargo wrote {path}, which git does not track; this run used the versions it chose."
            ));
            self.ctx.evaluator.forget();
            if let Some(written) = cjin_execution::read_written(&lock) {
                let hash = self.ctx.evaluator.now(cjin_rows::WT, &path).hash;
                self.own_locks.lock().unwrap_or_else(|e| e.into_inner())
                    .insert(path, cjin_execution::OwnWrite { hash, mode: written.mode, ended });
            }
        }
        if let Err(StepFault::Run(RunFault::Failed(error))) = &result {
            if let Some(why) = super::lock_absent::lock_absent(self.store.read_only, locked, error) {
                return Err(why.into());
            }
        }
        let meta = Arc::new(super::metadata_fault::metadata_fault(
            &format!("cargo {}", args.join(" ")),
            result, top, locked, seen,
        )?);
        self.metadata.lock().unwrap_or_else(|e| e.into_inner()).insert(workspace, meta.clone());
        Ok(meta)
    }
}
