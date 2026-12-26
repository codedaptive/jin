use super::{compiled_inputs::compiled_inputs, Cargo};
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn build_programs(&self, root: &str, workspace: &Path, owners: &[(String, String)], reason: &str)
        -> Result<(), cjin_runner::RunFault> {
        let was_pending = self.unpend_cache(workspace);
        if self.store.read_only {
            return Err(cjin_runner::RunFault::Failed(super::needs_build::needs_build(root)));
        }
        self.ask_versions(root, reason).inspect_err(|_| {
            self.bound_faults.move_to(root, &[root.to_owned(), super::fault_key::fault_key(workspace)]);
        })?;
        let meta = self.hold_target(root, self.workspace_meta(root)?)?;
        let target = Path::new(meta["target_directory"].as_str().ok_or_else(|| "missing target directory".to_owned())?);
        if self.reads.is_some() {
            self.fill_target(workspace, target)?;
        }
        let manifest = self.ctx.evaluator.top().join(root).join("Cargo.toml");
        let manifest = manifest.to_string_lossy();
        let mut args = ["build", "--profile", "test", "--keep-going", "--message-format=json", "--manifest-path",
            &manifest].map(String::from).to_vec();
        let mut wanted = Vec::new();
        for (owner, id) in owners {
            wanted.push(owner.clone());
            args.extend(["-p".into(), id.clone()]);
        }
        args.push("--bins".into());
        let (out, unobserved, _) = self.compile_args(workspace, &manifest, &meta, args, reason)?;
        let compiled = compiled_inputs(&out, workspace, target, &meta, self.ctx.evaluator, self.ctx.tracked)?;
        self.compiled.lock().unwrap_or_else(|e| e.into_inner()).extend(compiled);
        self.outputs.lock().unwrap_or_else(|e| e.into_inner()).collect(self, workspace, &meta, &out, &wanted, &unobserved)?;
        if was_pending {
            self.pend_cache(workspace, target.to_owned());
        }
        Ok(())
    }
}
