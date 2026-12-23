use super::{cargo, Cargo};
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn clean_packages(&self, workspace: &Path, manifest: &str, packages: &[String], reason: &str) -> Result<(), String> {
        let mut clean = procio::Cmd::new(cargo());
        clean.env = super::no_wrappers::no_wrappers().into_iter().chain(self.target_env(workspace))
            .map(|(k, v)| (k.into(), v.into())).collect();
        clean.cwd = Some(self.ctx.evaluator.top().into());
        clean.args = ["clean", "--profile", "test", "--manifest-path", manifest].map(Into::into).into();
        let locked = self.locked(workspace);
        if locked {
            clean.args.push("--locked".into());
        }
        for package in packages {
            clean.args.extend(["-p", package].map(std::ffi::OsString::from));
        }
        cjin_runner::run_bounded(&clean)?.output("cargo clean", reason)
            .map_err(|e| super::lock_stale::lock_stale(locked, &e).unwrap_or(e))?;
        Ok(())
    }
}
