//! The runner of each configured kind, as the procedure asks for them.
use crate::context::Context;
use cjin_cases::TestCase;
use cjin_runner::Runner;
use cjin_runner_cargo::Cargo;
use cjin_runner_pytest::Pytest;
use cjin_runner_swift::Swift;
use std::collections::BTreeSet;

pub(crate) struct Runners<'a> {
    pub cargo: Cargo<'a>,
    python: Pytest<'a>,
    swift: Swift<'a>,
}

impl<'a> Runners<'a> {
    pub(crate) fn new(
        ctx: &'a Context,
        reads: &'a (dyn cjin_store::BuildReads + Sync),
        events: &'a (dyn Fn(std::time::SystemTime) -> (BTreeSet<String>, bool) + Sync),
        ting: &'a (dyn cjin_ting::Ting + Sync),
        jobs: usize,
        plan: bool,
    ) -> Self {
        let execution = execution(ctx, events);
        let swift = Swift::new(execution, &ctx.visible, Some(ting), jobs);
        let swift = if plan { swift.planning() } else { swift };
        Self { cargo: Cargo::new(execution, &ctx.visible).with_build_reads(reads).with_ting(ting), python: Pytest(execution), swift }
    }

    /// The runners of `cjin init`, which lists tests and runs none: a Cargo package's test targets are built untraced,
    /// with no example and no doctest (ruling 70).
    pub(crate) fn for_listing(ctx: &'a Context, events: &'a (dyn Fn(std::time::SystemTime) -> (BTreeSet<String>, bool) + Sync),
        ting: &'a (dyn cjin_ting::Ting + Sync)) -> Self {
        let execution = execution(ctx, events);
        Self { cargo: Cargo::new(execution, &ctx.visible).listing_only().with_ting(ting), python: Pytest(execution), swift: Swift::new(execution, &ctx.visible, Some(ting), 1) }
    }
}

fn execution<'a>(ctx: &'a Context, events: &'a (dyn Fn(std::time::SystemTime) -> (BTreeSet<String>, bool) + Sync)) -> cjin_execution::Execution<'a> {
    cjin_execution::Execution {
        config: &ctx.config,
        tracked: &ctx.tracked,
        evaluator: &ctx.evaluator,
        state: &ctx.state,
        tools: ctx.tools.as_deref(),
        tracer: &cjin_tracer_procio::Procio,
        events: Some(events),
    }
}

impl cjin_procedure::Runners for Runners<'_> {
    fn runner(&self, kind: &str) -> &dyn Runner {
        match kind {
            "pytest" => &self.python,
            "swift" => &self.swift,
            _ => &self.cargo,
        }
    }

    fn prebuild(&self, roots: &[String]) {
        self.cargo.prebuild_cargo(roots);
    }

    fn prepare(&self, cases: &[(TestCase, Vec<String>)], jobs: usize) -> Result<BTreeSet<String>, String> {
        self.swift.prepare(cases, jobs)?;
        self.cargo.prebuild_selected(cases, jobs)
    }

    fn finish(&self) {
        self.cargo.finish_builds();
    }

    fn notes(&self) -> Vec<String> {
        let mut notes = self.cargo.notes();
        notes.extend(self.swift.notes());
        notes.extend(crate::protected_note::protected_note(self.cargo.protected(), self.python.protected()));
        notes
    }
}
