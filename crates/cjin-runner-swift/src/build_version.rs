use crate::Swift;
use cjin_cases::RunnerConfig;
use cjin_runner::{cmd, run_bounded, version_question};

impl Swift<'_> {
    pub(crate) fn build_version(&self, runner: &RunnerConfig, swift: &str, root: &str, reason: &str) -> Result<String, String> {
        let mut memo = self.versions.lock().unwrap_or_else(|e| e.into_inner());
        memo.entry((runner.name.clone(), root.to_string())).or_insert_with(|| {
            let question = cmd(swift, &["--version"], &self.ctx.evaluator.top().join(root), &[]);
            version_question(run_bounded(&question), "swift", "swift --version", "the Swift build", root, reason)
        }).clone()
    }
}
