mod files;
mod forget_first;
mod least_need;
mod left_out_path;
mod outcome;
#[cfg(test)]
mod outcome_tests;
mod record;
mod refused;
#[cfg(test)]
mod refused_tests;
mod run_unit;
mod run_watched;
mod schedule;
mod slow_line;
mod watch_slow;

use cjin_cases::TestCase;
use cjin_report::Report;
use cjin_runner::{RunError, TestRun};
use cjin_store::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;
use std::time::Duration;

#[derive(Default)]
pub struct Launch {
    pub files: BTreeMap<String, String>,
    pub per_case: BTreeSet<String>,
    pub candidates: BTreeSet<String>,
    pub exclusive: BTreeSet<String>,
    pub durations: BTreeMap<String, i64>,
    pub first: BTreeSet<String>,
    pub left_out: BTreeSet<String>,
    pub left_out_folders: BTreeSet<String>,
    pub read_left_out: Vec<(TestCase, String)>,
    pub faults: Faults,
    pub tracer_fault: bool,
    pub launched: usize,
    pub stopped: usize,
    pub replacing: bool,
    pub saved: Vec<String>,
    pub holding: BTreeMap<String, Vec<String>>,
}

const LEARNING: usize = 4;

fn mark(unusable: &OnceLock<String>, call: &str, error: String) {
    unusable.get_or_init(|| Unusable::of(&error).unwrap_or_else(|| Unusable::new(format!("{call}: {error}"))).to_string());
}

fn learn_programs(db: &dyn Store, case: &TestCase, programs: &[String], unusable: &OnceLock<String>) {
    for program in programs {
        if unusable.get().is_some() { return; }
        if let Err(error) = db.learn_program(&case.id, program) {
            mark(unusable, "learn_program", error);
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
        ready: impl Fn(Duration) -> bool + Sync,
        run: impl Fn(&[&TestCase]) -> Result<Vec<TestRun>, RunError> + Sync,
    ) -> Result<(), String> {
        let (starts, units): (Vec<_>, Vec<_>) = self.units(cases).into_iter().unzip();
        let mut left = outcome::Left::default();
        let mut handled = vec![false; cases.len()];
        let mut read_left_out = Vec::new();
        let this = &*self;
        let unusable = OnceLock::new();
        let forgotten = std::sync::Mutex::new(BTreeSet::new());
        let ready = |unit: &[&TestCase]| {
            ready(this.need(unit)) && forget_first::forget_first(this, db, unit, &forgotten, &unusable)
        };
        let learn =|unit: &[&TestCase], programs: &[String]| {
            for case in unit {
                learn_programs(db, case, programs, &unusable);
            }
        };
        let started = schedule::schedule(&units, jobs, &this.exclusive, ready,
            cjin_runner::stop_requested,
            |unit: &[&TestCase]| refused::refused(this, run_watched::run_watched(&this.file(unit[0]), || run(unit))),
            learn, LEARNING, |unit, batch| {
            let start = starts[unit];
            let mut completed = Vec::new();
            let mut go_on = true;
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
                match left.take(db, case, why, attempt, report, &unusable) {
                    Ok(Some(run)) => completed.push(record::Completed { case, why, run }),
                    Ok(None) => {}
                    Err(()) => go_on = false,
                }
            }
            record::record(this, db, platform, report, completed, &mut read_left_out, &unusable);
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
        if let Some(line) = unusable.into_inner().filter(|line| !report.findings.contains(line)) {
            report.findings.push(line);
        }
        left.result
    }
}
