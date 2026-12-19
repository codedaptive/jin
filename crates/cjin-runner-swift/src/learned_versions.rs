use crate::{swift_version::swift_version, Swift};
use cjin_cases::RunnerConfig;
use cjin_runner::{run_bounded, version_answer};
use std::process::Command;

impl Swift<'_> {
    pub(crate) fn learned_versions(&self, runner: &RunnerConfig) -> Option<Vec<(String, String)>> {
        if !self.ran.lock().unwrap_or_else(|e| e.into_inner()).contains(&runner.name) {
            return None;
        }
        let mut versions = self.versions.lock().unwrap_or_else(|e| e.into_inner());
        versions.entry(runner.name.clone()).or_insert_with(|| {
            version_answer(run_bounded(
                Command::new(self.swift(Some(runner))).arg("--version").current_dir(self.ctx.evaluator.top()),
            )).as_deref().and_then(swift_version)
        }).clone()
    }
}
