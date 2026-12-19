use super::{cargo, toolchain_env, Cargo};
use cjin_runner::{run_bounded, version_question};
use std::process::Command;

impl Cargo<'_> {
    pub(super) fn ask_cargo(&self, root: &str) -> Result<(), String> {
        if self.listing_only {
            return Ok(());
        }
        self.asked.lock().unwrap_or_else(|e| e.into_inner()).entry(root.to_owned()).or_insert_with(|| {
            version_question(run_bounded(
                Command::new(cargo()).arg("-V").current_dir(self.ctx.evaluator.top().join(root)).envs(toolchain_env()),
            ), "cargo", "cargo -V", root)
        }).as_ref().map(|_| ()).map_err(Clone::clone)
    }
}
