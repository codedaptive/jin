use super::{cargo, Cargo};
use std::path::Path;
use std::time::Duration;

impl Cargo<'_> {
    pub(super) fn clean_packages(&self, workspace: &Path, manifest: &str, packages: &[String], reason: &str,
        (limit, bounded): (Duration, bool)) -> Result<(), String> {
        let mut clean = std::process::Command::new(cargo());
        clean.envs(super::no_wrappers::no_wrappers());
        clean.envs(self.target_env(workspace));
        clean.current_dir(self.ctx.evaluator.top()).args(["clean", "--profile", "test", "--manifest-path", manifest]);
        for package in packages {
            clean.args(["-p", package]);
        }
        cjin_runner::run_bounded_within(&mut clean, limit, bounded)?.output("cargo clean", reason)?;
        Ok(())
    }
}
