mod bounded_attempts;
mod files;
mod outcome;
#[cfg(test)]
mod outcome_tests;
mod record;
mod retry_alone;
mod schedule;
#[cfg(test)]
mod schedule_tests;

use cjin_cases::TestCase;
use cjin_report::Report;
use cjin_runner::{RunError, TestRun};
use cjin_store::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;
use std::time::Duration;

type Attempt = Result<TestRun, RunError>;

fn stops(error: &RunError) -> bool {
    matches!(error, RunError::Fatal(_))
}

#[derive(Default)]
pub struct Launch {
    pub files: BTreeMap<String, String>,
    pub per_case: BTreeSet<String>,
    pub candidates: BTreeSet<String>,
    pub exclusive: BTreeSet<String>,
    pub durations: BTreeMap<String, i64>,
    pub left_out: BTreeSet<String>,
    pub left_out_folders: BTreeSet<String>,
    pub read_left_out: Vec<(TestCase, String)>,
    pub refused: usize,
    pub faults: Faults,
    pub tracer_fault: bool,
    pub launched: usize,
    pub stopped: usize,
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
        let units = self.units(cases);
        let starts: Vec<usize> = units.iter().scan(0, |at, unit| {
            let start = *at;
            *at += unit.len();
            Some(start)
        }).collect();
        let mut left = outcome::Left { refusals: report.refusal.take().into_iter().collect(), ..outcome::Left::default() };
        let mut handled = vec![false; cases.len()];
        let mut read_left_out = Vec::new();
        let this = &*self;
        let unusable = OnceLock::new();
        let learn = |unit: &[&TestCase], programs: &[String]| {
            for case in unit {
                learn_programs(db, case, programs, &unusable);
            }
        };
        let started = schedule::schedule(&units, jobs, &this.exclusive, |unit| this.need(unit), ready,
            cjin_runner::stop_requested, run, learn, LEARNING, |unit, attempts| {
            let start = starts[unit];
            let mut completed = Vec::new();
            let mut go_on = true;
            for (offset, attempt) in attempts.into_iter().enumerate() {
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
        if !left.refusals.is_empty() {
            report.refusal = Some(left.refusals.join("\n"));
        }
        self.read_left_out.extend(read_left_out);
        self.refused += left.refused;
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
