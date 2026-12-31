use crate::context::Context;
use crate::missing_reads::MissingReads;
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
        rows: &'a (dyn cjin_rows::RowSource + Sync),
        reads: &'a MissingReads<'a>,
        events: &'a (dyn Fn(std::time::SystemTime) -> (BTreeSet<String>, bool) + Sync),
        ting: Option<&'a (dyn cjin_ting::Ting + Sync)>,
        jobs: usize,
        plan: bool,
    ) -> Self {
        let execution = execution(ctx, rows, events);
        let swift = Swift::new(execution, ting, jobs);
        let swift = if plan { swift.planning() } else { swift };
        let cargo = Cargo::new(execution).with_build_reads(reads);
        let cargo = if let Some(t) = ting { cargo.with_ting(t) } else { cargo };
        Self { cargo, python: Pytest(execution), swift }
    }

    pub(crate) fn for_listing(ctx: &'a Context, events: &'a (dyn Fn(std::time::SystemTime) -> (BTreeSet<String>, bool) + Sync),
        ting: &'a (dyn cjin_ting::Ting + Sync)) -> Self {
        let execution = execution(ctx, &ctx.evaluator, events);
        Self { cargo: Cargo::new(execution).listing_only().with_ting(ting), python: Pytest(execution), swift: Swift::new(execution, Some(ting), 1) }
    }
}

fn execution<'a>(
    ctx: &'a Context,
    rows: &'a (dyn cjin_rows::RowSource + Sync),
    events: &'a (dyn Fn(std::time::SystemTime) -> (BTreeSet<String>, bool) + Sync),
) -> cjin_execution::Execution<'a> {
    cjin_execution::Execution {
        config: &ctx.config,
        tracked: &ctx.tracked,
        evaluator: rows,
        state: &ctx.state,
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

    fn prebuild(&self, roots: &[String], end: std::time::Instant) {
        self.cargo.prebuild_cargo(roots, end);
    }

    fn prepare(&self, cases: &[(TestCase, Vec<String>)], jobs: usize) -> Result<BTreeSet<String>, String> {
        self.swift.prepare(cases, jobs)?;
        self.cargo.prebuild_selected(cases, jobs)
    }

    fn finish(&self) {
        self.cargo.finish_builds();
        self.swift.finish_builds();
    }

    fn notes(&self) -> Vec<String> {
        joined([
            self.cargo.notes(),
            self.python.notes(),
            self.swift.notes(),
            crate::protected_note::protected_note(self.cargo.protected(), self.python.protected())
                .into_iter().collect(),
        ])
    }
}

fn joined(lists: impl IntoIterator<Item = Vec<String>>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    lists.into_iter().flatten().filter(|line| seen.insert(line.clone())).collect()
}

#[path = "runners_with_base.rs"]
mod with_base;

#[cfg(test)]
#[path = "runners_tests.rs"]
mod runners_tests;

#[cfg(test)]
#[path = "runners_finish_tests.rs"]
mod runners_finish_tests;
