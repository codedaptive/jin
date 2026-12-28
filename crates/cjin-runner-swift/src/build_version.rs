use crate::Swift;
use cjin_cases::RunnerConfig;
use cjin_runner::{cmd, run_judged, version_question, Judge};

const QUESTION_JUDGE: Judge = Judge::Answer;

impl Swift<'_> {
    pub(crate) fn build_version(&self, runner: &RunnerConfig, swift: &str, root: &str, reason: &str) -> Result<String, cjin_runner::StepFault> {
        let mut memo = self.versions.lock().unwrap_or_else(|e| e.into_inner());
        memo.entry((runner.name.clone(), root.to_string())).or_insert_with(|| {
            let question = cmd(swift, &["--version"], &self.ctx.evaluator.top().join(root), &[]);
            let ended = run_judged(&question, QUESTION_JUDGE);
            if let Some(fault) = ended.as_ref().ok().and_then(|end| end.fault.as_ref()) {
                self.bound_faults.record(root, fault.clone());
            }
            version_question(ended, "swift", "swift --version", "the Swift build", root, reason)
        }).clone()
    }
}

#[cfg(test)]
#[path = "build_version_tests.rs"]
mod tests;
