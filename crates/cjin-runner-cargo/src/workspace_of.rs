use super::{metadata_fault::metadata_fault, run_cargo::run_cargo, Cargo};
use std::path::PathBuf;

impl Cargo<'_> {
    pub(super) fn workspace_of(&self, root: &str) -> Result<PathBuf, cjin_runner::StepFault> {
        let workspaces = || self.workspaces.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(cached) = workspaces().get(root) {
            return cached.clone();
        }
        let top = self.ctx.evaluator.top();
        let folder = top.join(root);
        let manifest = folder.join("Cargo.toml");
        let args = ["metadata", "--format-version", "1", "--no-deps", "--manifest-path", &manifest.to_string_lossy(), "--locked"];
        let result = metadata_fault(
            &format!("cargo {}", args.join(" ")),
            run_cargo(&args, top, &[], "listing-timeout", &self.bound_faults, root),
            top, false, std::time::Instant::now(),
        ).map(|meta| meta["workspace_root"].as_str().map(PathBuf::from).unwrap_or(folder));
        workspaces().entry(root.to_owned()).or_insert(result).clone()
    }
}
