use super::{cargo, cargo_versions::cargo_versions, rustc_vv::rustc_vv, toolchain_env, Cargo};
use cjin_cases::RunnerConfig;
use cjin_runner::{run_bounded, version_answer};
use std::process::Command;

impl Cargo<'_> {
    pub(super) fn learned_versions(&self, runner: &RunnerConfig) -> Option<Vec<(String, String)>> {
        if !self.ran.lock().unwrap_or_else(|e| e.into_inner()).contains(&runner.name) {
            return None;
        }
        self.versions.get_or_init(|| {
            cargo_versions(
                rustc_vv().as_deref(),
                version_answer(run_bounded(
                    Command::new(cargo()).arg("-V").current_dir(self.ctx.evaluator.top()).envs(toolchain_env()),
                )).as_deref(),
            )
        }).clone()
    }
}
