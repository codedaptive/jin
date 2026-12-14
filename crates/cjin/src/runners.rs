//! Select a runner for each configured source.
use crate::context::Context;
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use cjin_runner_pytest::Pytest;
pub(crate) struct Runners<'a> {
    pub cargo: Cargo<'a>,
    python: Pytest<'a>,
}
impl<'a> Runners<'a> {
    pub(crate) fn new(
        ctx: &'a Context,
        reads: &'a (dyn cjin_store::BuildReads + Sync),
        events: &'a (dyn Fn(std::time::SystemTime) -> (std::collections::BTreeSet<String>, bool) + Sync),
    ) -> Self {
        let execution = cjin_execution::Execution {
            config: &ctx.config,
            tracked: &ctx.tracked,
            evaluator: &ctx.evaluator,
            state: &ctx.state,
            tools: ctx.tools.as_deref(),
            tracer: &cjin_tracer_procio::Procio,
            events: Some(events),
        };
        Self { cargo: Cargo::new(execution, &ctx.visible).with_build_reads(reads), python: Pytest(execution) }
    }
    pub(crate) fn select(&self, kind: &str) -> &dyn Runner {
        if kind == "pytest" {
            &self.python
        } else {
            &self.cargo
        }
    }
}
