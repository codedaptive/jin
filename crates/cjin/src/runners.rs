use crate::context::Context;
use crate::failed_first::FailedFirst;
use crate::missing_reads::MissingReads;
use crate::unbuilt_roots::unbuilt_roots;
use cjin_cases::TestCase;
use cjin_runner::{Permit, RunError, Runner};
use cjin_runner_cargo::Cargo;
use cjin_runner_pytest::Pytest;
use cjin_runner_swift::Swift;
use std::collections::BTreeSet;

pub(crate) struct Runners<'a> {
    cargo: FailedFirst<Cargo<'a>>,
    python: Pytest<'a>,
    swift: Swift<'a>,
    unbuilt: BTreeSet<String>,
}

impl<'a> Runners<'a> {
    pub(crate) fn new(
        ctx: &'a Context,
        rows: &'a (dyn cjin_rows::RowSource + Sync),
        reads: &'a MissingReads<'a>,
        events: &'a (dyn Fn(std::time::SystemTime) -> cjin_rows::WatchedChanges + Sync),
        ting: Option<&'a (dyn cjin_ting::Ting + Sync)>,
        plan: bool,
        permit: &'a dyn Permit,
    ) -> Self {
        let execution = execution(ctx, rows, events, permit);
        let swift = Swift::new(execution, ting).with_left_out(&ctx.left_out);
        let swift = if plan { swift.planning() } else { swift };
        let cargo = Cargo::new(execution).with_build_reads(reads);
        let cargo = match ting {
            Some(ting) => cargo.with_ting(ting),
            None => cargo,
        };
        let cargo = cargo.with_left_out(&ctx.left_out);
        let cargo = if plan { cargo.read_only() } else { cargo };
        Self {
            cargo: FailedFirst::new(cargo, ctx.failed.clone()),
            python: Pytest::new(execution),
            swift,
            unbuilt: unbuilt_roots(&ctx.config, &ctx.failed),
        }
    }

    pub(crate) fn for_listing(ctx: &'a Context, events: &'a (dyn Fn(std::time::SystemTime) -> cjin_rows::WatchedChanges + Sync),
        ting: &'a (dyn cjin_ting::Ting + Sync)) -> Self {
        let execution = execution(ctx, &ctx.evaluator, events, crate::look_permit::look_permit());
        let cargo = Cargo::new(execution).listing_only().with_ting(ting).with_left_out(&ctx.left_out);
        Self {
            cargo: FailedFirst::new(cargo, ctx.failed.clone()),
            python: Pytest::new(execution),
            swift: Swift::new(execution, Some(ting)).with_left_out(&ctx.left_out),
            unbuilt: unbuilt_roots(&ctx.config, &ctx.failed),
        }
    }
}

fn execution<'a>(
    ctx: &'a Context,
    rows: &'a (dyn cjin_rows::RowSource + Sync),
    events: &'a (dyn Fn(std::time::SystemTime) -> cjin_rows::WatchedChanges + Sync),
    permit: &'a dyn Permit,
) -> cjin_execution::Execution<'a> {
    cjin_execution::Execution {
        config: &ctx.config,
        tracked: &ctx.tracked,
        evaluator: rows,
        state: ctx.state.as_deref().unwrap_or(&ctx.state_folder),
        tools: ctx.tools.as_deref(),
        tracer: &cjin_tracer_procio::Procio,
        events: Some(events),
        permit,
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
        let whole: Vec<String> = roots.iter().filter(|root| !self.unbuilt.contains(*root)).cloned().collect();
        self.cargo.inner().prebuild_cargo(&whole);
    }

    fn prepare(&self, cases: &[(TestCase, Vec<String>)], jobs: usize) -> Result<BTreeSet<String>, RunError> {
        self.swift.prepare(cases)?;
        self.cargo.inner().prebuild_selected(cases, jobs).map_err(RunError::from)
    }

    fn finish(&self) {
        self.cargo.inner().finish_builds();
    }

    fn notes(&self) -> Vec<String> {
        let mut notes = self.cargo.inner().notes();
        notes.extend(self.swift.notes());
        notes.extend(self.python.notes());
        notes.extend(crate::protected_note::protected_note(self.cargo.inner().protected(), self.python.protected()));
        notes
    }
}

#[path = "runners_with_base.rs"]
mod with_base;
#[cfg(test)]
#[path = "runners_tests.rs"]
mod runners_tests;
