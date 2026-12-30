mod can_write;
mod failed_roots;
mod failure;
mod failures;
mod file_runs;
mod files;
mod latch;
#[cfg(test)] mod case_files;
mod learn_programs;
mod left_out_path;
mod mark;
mod noted;
mod on_time;
mod outcome;
#[cfg(test)] mod outcome_tests;
mod stop_fault;
mod stop_met;
#[cfg(test)] mod stop_met_tests;
mod ranked;
mod record;
mod refused;
#[cfg(test)] mod refused_tests;
mod run_unit;
mod run_watched;
mod save_made_with;
mod schedule;
mod slow_line;
mod take_fatal;
mod unkept_line;
mod unseen_every_run;
mod watch_slow;

use cjin_cases::TestCase;
use cjin_report::Report;
use cjin_runner::{met_in_order, FatalReach, MetFault, Permit, RunError, TestRun};
use cjin_store::*;
use latch::Latch;
use learn_programs::learn_programs;
use mark::mark;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub struct Launch {
    pub roots: BTreeMap<String, String>,
    pub files: BTreeMap<String, String>,
    pub kinds: RunnerKinds,
    pub per_case: BTreeSet<String>,
    pub candidates: BTreeSet<String>,
    pub exclusive: BTreeSet<String>,
    pub durations: BTreeMap<String, i64>,
    pub file_durations: BTreeMap<String, i64>,
    pub left_out: BTreeSet<String>,
    pub left_out_folders: BTreeSet<String>,
    pub read_left_out: Vec<(TestCase, String)>,
    pub faults: Faults,
    pub pending_faults: Vec<MetFault>,
    pub tracer_fault: bool,
    pub launched: usize,
    pub stopped: usize,
    pub end: Option<cjin_runner::RunFault>,
}

type Versions<'a> = dyn Fn(&TestCase) -> (String, Option<Vec<(String, String)>>) + Sync + 'a;

type WriteGate<'a> = (&'a Latch, &'a dyn Permit);
const LEARNING: usize = 4;

impl Launch {
    #[allow(clippy::too_many_arguments)]
    pub fn run(
        &mut self,
        db: &(dyn Store + Sync), platform: &str,
        cases: &[(TestCase, Vec<String>)], report: &mut Report,
        jobs: usize, permit: &dyn Permit,
        versions: impl Fn(&TestCase) -> (String, Option<Vec<(String, String)>>) + Sync,
        run: impl Fn(&[&TestCase]) -> Result<Vec<TestRun>, RunError> + Sync,
    ) -> Result<(), cjin_runner::RunFault> {
        self.end = None;
        if report.faults.iter().any(|fault| FatalReach::of(&fault.line()) == FatalReach::EveryLaunch) {
            permit.halt();
            report.pending.extend_from_slice(cases);
            report.remaining = report.pending.len();
            return Ok(());
        }
        let (starts, units): (Vec<_>, Vec<_>) = self.units(cases).into_iter().unzip();
        permit.open(&self.durations, &self.file_durations, &self.files);
        let before = permit.count();
        let mut left = outcome::Left::default();
        let mut handled = vec![false; cases.len()];
        let mut read_left_out = Vec::new();
        let this = &*self;
        let latch = Latch::default();
        let learn = |unit: &[&TestCase], programs: &[String]| {
            for case in unit { learn_programs(db, case, programs, (&latch, permit)); }
        };
        let met = left.stop.clone();
        let failed = failed_roots::FailedRoots::new(&this.roots);
        let returned = left.returned.clone();
        let stop = schedule::schedule(|unit| failed.contains(unit[0]), &units, jobs, &this.exclusive, permit,
            cjin_runner::deadline(), cjin_runner::stop_requested_at, &met,
            |unit: &[&TestCase]| noted::noted(&returned, unit, failed.attempt(unit[0], || {
                refused::refused(this, run_watched::run_watched(&this.file(unit[0]), || run(unit)))
            })),
            learn, LEARNING, |unit, batch, late| {
            outcome::Left::late(late, report);
            let start = starts[unit];
            let mut completed = Vec::new();
            let mut go_on = true;
            let unkept = unkept_line::unkept_line(batch.iter().map(|(offset, attempt)|
                (cases[start + offset].0.id.as_str(), attempt.as_ref())));
            for (offset, attempt) in batch {
                let (case, why) = &cases[start + offset];
                if !go_on {
                    if let Some(Ok(run)) = attempt {
                        handled[start + offset] = true;
                        completed.push(record::Completed { case, why, run });
                    }
                    continue;
                }
                handled[start + offset] = true;
                if let Some(line) = attempt.as_ref().and_then(|a| a.as_ref().err()).and_then(RunError::fatal_line) {
                    failed.note(case, &line);
                }
                match left.take(db, case, why, attempt, report, (&latch, permit)) {
                    Ok(Some(run)) => completed.push(record::Completed { case, why, run }),
                    Ok(None) => {}
                    Err(()) => go_on = false,
                }
            }
            if let Some(line) = unkept {
                report.keep_first_unkept_line(&line);
                outcome::Left::finding(report, line);
            }
            record::record(this, db, platform, report, completed, &mut read_left_out, (&latch, permit), &versions);
            go_on && left.result.is_ok()
        });
        self.launched += permit.count().saturating_sub(before);
        report.pending.extend(cases.iter().zip(&handled).filter(|(_, done)| !**done).map(|(case, _)| case.clone()));
        report.remaining = report.pending.len();
        self.read_left_out.extend(read_left_out.into_iter().chain(left.read_left_out));
        self.faults.extend(left.faults);
        self.pending_faults = met_in_order(&left.pending_faults).into_iter().cloned().collect();
        self.tracer_fault |= left.tracer_fault;
        self.stopped += left.stopped;
        if let Some(line) = latch.unusable.into_inner() { outcome::Left::finding(report, line); }
        let failures = failures::failures(left.result.err().into_iter().chain(left.scoped).collect(), latch.refused.into_inner(), permit.shut_at(), left.build_failed);
        let times = (cjin_runner::deadline(), cjin_runner::stop_requested_at(), std::time::Instant::now());
        ranked::ranked(self, report, &met, stop, failures, times)
    }
}
