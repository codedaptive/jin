//! Select a runner for each configured source.
use cjin_execution::Context;
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use cjin_runner_pytest::Pytest;
pub(crate) struct Runners<'a> {
    pub cargo: Cargo<'a>,
    python: Pytest<'a>,
}
impl<'a> Runners<'a> {
    pub(crate) fn new(ctx: &'a Context) -> Self {
        Self { cargo: Cargo::new(ctx, std::process::Command::output), python: Pytest(ctx) }
    }
    pub(crate) fn select(&self, kind: &str) -> &dyn Runner {
        if kind == "pytest" {
            &self.python
        } else {
            &self.cargo
        }
    }
}
