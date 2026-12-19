use super::{cargo, Cargo};

impl Cargo<'_> {
    pub(super) fn clean_packages(&self, manifest: &str, packages: &[String]) -> Result<(), String> {
        let mut clean = std::process::Command::new(cargo());
        clean.envs(self.target_env());
        clean.current_dir(self.ctx.evaluator.top()).args(["clean", "--profile", "test", "--manifest-path", manifest]);
        for package in packages {
            clean.args(["-p", package]);
        }
        cjin_runner::run_bounded(&mut clean)?.output("cargo clean")?;
        Ok(())
    }
}
