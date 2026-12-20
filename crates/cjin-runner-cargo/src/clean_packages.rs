use super::{cargo, Cargo};
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn clean_packages(&self, workspace: &Path, manifest: &str, packages: &[String], reason: &str) -> Result<(), String> {
        let mut clean = std::process::Command::new(cargo());
        clean.envs(super::no_wrappers::no_wrappers());
        clean.envs(self.target_env(workspace));
        clean.current_dir(self.ctx.evaluator.top()).args(["clean", "--profile", "test", "--manifest-path", manifest]);
        if self.locked(workspace) {
            clean.arg("--locked");
        }
        for package in packages {
            clean.args(["-p", package]);
        }
        cjin_runner::run_bounded(&mut clean)?.output("cargo clean", reason)?;
        Ok(())
    }
}
