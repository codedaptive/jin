use crate::{cargo, toolchain_env, Cargo};
use cjin_runner::{cmd, run_bounded, version_question};

impl Cargo<'_> {
    pub(super) fn question(&self, root: &str, stopped: &str, reason: &str, tool: &str, arg: &str) -> Result<String, String> {
        let program = if tool == "cargo" { cargo() } else { tool.into() };
        let env = toolchain_env(cfg!(windows), |key| std::env::var(key).ok());
        let asked = cmd(program, &[arg], &self.ctx.evaluator.top().join(root), &env);
        version_question(run_bounded(&asked), tool, &format!("{tool} {arg}"), stopped, root, reason)
    }
}
