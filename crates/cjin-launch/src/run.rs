use crate::{
    attempt_left::AttemptLeft, failed_roots, failures, latch::Latch, learn_programs::learn_programs, noted, outcome,
    ranked, record, refused, run_watched, schedule, unkept_line, Launch, LEARNING,
};
use cjin_cases::TestCase;
use cjin_report::Report;
use cjin_runner::{met_in_order, FatalReach, Permit, RunError, TestRun};
use cjin_store::Store;
use std::sync::PoisonError;
use std::time::{Instant, SystemTime};

impl Launch {
    #[allow(clippy::too_many_arguments)]
    pub fn run(
        &mut self,
        db: &(dyn Store + Sync), settlement: &dyn cjin_store::RunSettlement, platform: &str,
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
        let mut staged_runs = Vec::new();
        let this = &*self;
        let latch = Latch::default();
        let learn = |unit: &[&TestCase], programs: &[String]| {
            for case in unit { learn_programs(db, case, programs, (&latch, permit)); }
        };
        let met = left.stop.clone();
        let failed = failed_roots::FailedRoots::new(&this.roots);
        let returned = left.returned.clone();
        let missing_times = left.missing_times.clone();
        let attempts = AttemptLeft::default();
        let timed = |unit: &[&TestCase]| {
            let started = SystemTime::now();
            let started_monotonic = Instant::now();
            let outcome = run(unit);
            let ended_at = SystemTime::now();
            let ended_monotonic = Instant::now();
            if !matches!(&outcome, Ok(runs) if runs.len() == unit.len()) {
                missing_times.lock().unwrap_or_else(PoisonError::into_inner).extend(
                    unit.iter().map(|case| (outcome::Left::occurrence(case), (started, started_monotonic, ended_at, ended_monotonic))),
                );
            }
            outcome
        };
        let stop = schedule::schedule(|unit| failed.contains(unit[0]), &units, jobs, &this.exclusive, permit,
            cjin_runner::deadline(), cjin_runner::stop_requested_at, &met,
            |unit: &[&TestCase]| {
                let outcome = noted::noted(&returned, unit, failed.attempt(unit[0], || {
                    refused::refused(this, run_watched::run_watched(&this.file(unit[0]), || timed(unit)))
                }));
                attempts.note(unit, &outcome);
                outcome
            },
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
                        completed.push(record::Completed { case, why, tests_left: attempts.take(case), run });
                    }
                    continue;
                }
                handled[start + offset] = true;
                if let Some(line) = attempt.as_ref().and_then(|a| a.as_ref().err()).and_then(RunError::fatal_line) {
                    failed.note(case, &line);
                }
                match left.take(db, case, why, attempt, report, (&latch, permit)) {
                    Ok(Some(run)) => completed.push(record::Completed { case, why, tests_left: attempts.take(case), run }),
                    Ok(None) => {}
                    Err(()) => go_on = false,
                }
            }
            if let Some(line) = unkept {
                report.keep_first_unkept_line(&line);
                outcome::Left::finding(report, line);
            }
            staged_runs.extend(record::record(this, db, settlement, platform, report, completed, &mut read_left_out, (&latch, permit), &versions));
            go_on && left.result.is_ok()
        });
        self.launched += permit.count().saturating_sub(before);
        self.staged_runs.extend(staged_runs);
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
