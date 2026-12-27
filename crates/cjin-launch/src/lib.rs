mod can_write;
mod files;
mod latch;
mod launch_stop;
#[cfg(test)]
mod launch_stop_tests;
mod least_need;
mod left_out_path;
mod mark;
mod on_time;
mod outcome;
#[cfg(test)]
mod outcome_tests;
mod ready;
pub use ready::Ready;
mod stop_fault;
mod stop_met;
#[cfg(test)]
mod stop_met_tests;
mod record;
mod refused;
#[cfg(test)]
mod refused_tests;
mod run_unit;
mod run_watched;
mod save_made_with;
mod schedule;
mod slow_line;
mod unkept_line;
mod unseen_every_run;
mod watch_slow;

use cjin_cases::TestCase;
use cjin_report::Report;
use cjin_runner::{RunError, TestRun};
use cjin_store::*;
use latch::Latch;
use mark::mark;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

#[derive(Default)]
pub struct Launch {
    pub files: BTreeMap<String, String>,
    pub kinds: RunnerKinds,
    pub per_case: BTreeSet<String>,
    pub candidates: BTreeSet<String>,
    pub exclusive: BTreeSet<String>,
    pub durations: BTreeMap<String, i64>,
    pub left_out: BTreeSet<String>,
    pub left_out_folders: BTreeSet<String>,
    pub read_left_out: Vec<(TestCase, String)>,
    pub faults: Faults,
    pub tracer_fault: bool,
    pub launched: usize,
    pub stopped: usize,
}

type Versions<'a> = dyn Fn(&TestCase) -> (String, Option<Vec<(String, String)>>) + Sync + 'a;

const LEARNING: usize = 4;

fn learn_programs(db: &dyn Store, case: &TestCase, programs: &[String], latch: &Latch) {
    for program in programs {
        if !latch.can_write() { return; }
        if let Err(error) = db.learn_program(&case.id, program) {
            mark(latch, "learn_program", error);
            return;
        }
    }
}

impl Launch {
    #[allow(clippy::too_many_arguments)]
    pub fn run(
        &mut self,
        db: &(dyn Store + Sync),
        platform: &str,
        cases: &[(TestCase, Vec<String>)],
        report: &mut Report,
        jobs: usize,
        ready: impl Fn(Duration) -> Ready + Sync,
        versions: impl Fn(&TestCase) -> (String, Option<Vec<(String, String)>>) + Sync,
        run: impl Fn(&[&TestCase]) -> Result<Vec<TestRun>, RunError> + Sync,
    ) -> Result<(), cjin_runner::RunFault> {
        let (starts, units): (Vec<_>, Vec<_>) = self.units(cases).into_iter().unzip();
        let mut left = outcome::Left::default();
        let mut handled = vec![false; cases.len()];
        let mut read_left_out = Vec::new();
        let this = &*self;
        let latch = Latch::default();
        let learn = |unit: &[&TestCase], programs: &[String]| {
            for case in unit {
                learn_programs(db, case, programs, &latch);
            }
        };
        let met = left.stop.clone();
        let (started, stop) = schedule::schedule(&units, jobs, &this.exclusive, |unit| this.need(unit), ready,
            cjin_runner::deadline(), cjin_runner::stop_requested_at, || !latch.can_write(), &met,
            |unit: &[&TestCase]| refused::refused(this, run_watched::run_watched(&this.file(unit[0]), || run(unit))),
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
                match left.take(db, case, why, attempt, report, &latch) {
                    Ok(Some(run)) => completed.push(record::Completed { case, why, run }),
                    Ok(None) => {}
                    Err(()) => go_on = false,
                }
            }
            if let Some(line) = unkept {
                if report.unkept_line.is_none() { report.keep_first_unkept_line(&line); }
                else { outcome::Left::finding(report, line); }
            }
            record::record(this, db, platform, report, completed, &mut read_left_out, &latch, &versions);
            go_on && left.result.is_ok()
        });
        left.launched = started;
        report.pending.extend(cases.iter().zip(&handled).filter(|(_, done)| !**done).map(|(case, _)| case.clone()));
        report.remaining = report.pending.len();
        self.read_left_out.extend(read_left_out);
        self.read_left_out.extend(left.read_left_out);
        self.faults.extend(left.faults);
        self.tracer_fault |= left.tracer_fault;
        self.launched += left.launched;
        self.stopped += left.stopped;
        if let Some(line) = latch.unusable.into_inner() { outcome::Left::finding(report, line); }
        left.result?;
        if let Some(text) = latch.refused.into_inner() {
            return Err(cjin_runner::RunFault::Failed(text));
        }
        match stop {
            Some(kind) => Err(met.fault(kind)),
            None => Ok(()),
        }
    }
}
