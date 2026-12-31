use super::{cargo, Cargo};
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn clean_packages(&self, workspace: &Path, manifest: &str, packages: &[String], reason: &str) -> Result<(), cjin_runner::StepFault> {
        let mut clean = procio::Cmd::new(cargo());
        clean.env = super::no_wrappers::no_wrappers().into_iter().chain(self.target_env(workspace))
            .map(|(k, v)| (k.into(), v.into())).collect();
        let top = self.ctx.evaluator.top();
        clean.cwd = Some(top.into());
        clean.args = ["clean", "--profile", "test", "--manifest-path", manifest].map(Into::into).into();
        let locked = self.locked(workspace);
        if locked {
            clean.args.push("--locked".into());
        }
        for package in packages {
            clean.args.extend(["-p", package].map(std::ffi::OsString::from));
        }
        let mut ended = cjin_runner::run_bounded(&clean)?;
        self.bound_faults.keep(&super::fault_key::fault_key(workspace), &mut ended);
        let seen = ended.seen;
        ended.output("cargo clean", reason)
            .map_err(|e| super::workspace_run_fault::workspace_run_fault(top, locked, e, seen))?;
        Ok(())
    }
}
