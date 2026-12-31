use crate::{cargo, toolchain_env, Cargo};
use cjin_runner::{cmd, run_judged, version_question, Judge, StepFault};

const QUESTION_JUDGE: Judge = Judge::Answer;

impl Cargo<'_> {
    pub(super) fn question(&self, root: &str, stopped: &str, reason: &str, tool: &str, arg: &str) -> Result<String, StepFault> {
        let program = if tool == "cargo" { cargo() } else { tool.into() };
        let env = toolchain_env(cfg!(windows), |key| std::env::var(key).ok());
        let asked = cmd(program, &[arg], &self.ctx.evaluator.top().join(root), &env);
        let ended = run_judged(&asked, QUESTION_JUDGE);
        if let Some(fault) = ended.as_ref().ok().and_then(|end| end.fault.clone()) {
            self.bound_faults.record(root, fault);
        }
        version_question(ended, tool, &format!("{tool} {arg}"), stopped, root, reason)
    }
}

#[cfg(test)]
#[path = "question_tests.rs"]
mod tests;
