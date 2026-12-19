use super::{cargo, toolchain_env, Cargo};
use cjin_runner::{run_bounded, version_question};
use std::process::Command;

pub(super) type Answer = Result<(String, String), String>;

impl Cargo<'_> {
    pub(super) fn ask_cargo(&self, root: &str) -> Result<(), String> {
        if self.listing_only {
            return Ok(());
        }
        let memo = || self.asked.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(answer) = memo().get(root) {
            return answer.as_ref().map(|_| ()).map_err(Clone::clone);
        }
        let dir = self.ctx.evaluator.top().join(root);
        let ask = |command: &mut Command, tool, asked| {
            version_question(run_bounded(command.current_dir(&dir).envs(toolchain_env())), tool, asked, root)
        };
        let answer = ask(Command::new(cargo()).arg("-V"), "cargo", "cargo -V").and_then(|cargo| {
            ask(Command::new("rustc").arg("-vV"), "rustc", "rustc -vV").map(|rustc| (rustc, cargo))
        });
        memo().entry(root.to_owned()).or_insert(answer).as_ref().map(|_| ()).map_err(Clone::clone)
    }
}
