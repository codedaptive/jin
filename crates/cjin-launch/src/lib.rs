//! Launching the selected tests, a file's tests together, and saving each file's results as its run finishes.
mod files;
mod outcome;
mod record;
mod schedule;

use cjin_cases::TestCase;
use cjin_report::Report;
use cjin_runner::{RunError, TestRun};
use cjin_store::*;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

/// How the selected tests are launched, and what the launches left: the file each test is written in, the files
/// whose cases run one per process, those whose cases run apart after diverging inputs, the tests that need the
/// workers to themselves, each test's stored duration in milliseconds; then how many were refused, the faults, whether
/// the tracer failed, and how many file runs were started.
#[derive(Default)]
pub struct Launch {
    pub files: BTreeMap<String, String>,
    pub per_case: BTreeSet<String>,
    pub candidates: BTreeSet<String>,
    pub exclusive: BTreeSet<String>,
    pub durations: BTreeMap<String, i64>,
    pub refused: usize,
    pub faults: Faults,
    pub tracer_fault: bool,
    pub launched: usize,
}

impl Launch {
    /// Runs `cases` (each with why it was picked), a file's tests together in one run and `jobs` file runs at once,
    /// in order. Before each launch, the retry of an unclear file run's tests one at a time included, `ready` is asked
    /// whether the time that run needs (`need`) is left; once it says no, nothing more starts and the rest are left
    /// pending. Each file run's results are saved as it finishes (ruling 51), so a run stopped or killed keeps what it
    /// finished. Only an infrastructure failure stops the launches early.
    #[allow(clippy::too_many_arguments)]
    pub fn run(
        &mut self,
        db: &dyn Store,
        platform: &str,
        cases: &[(TestCase, Vec<String>)],
        report: &mut Report,
        jobs: usize,
        ready: impl Fn(Duration) -> bool + Sync,
        run: impl Fn(&[&TestCase]) -> Result<Vec<TestRun>, RunError> + Sync,
    ) -> Result<(), String> {
        let units: Vec<Vec<&TestCase>> = cases.chunk_by(|a, b| self.together(&a.0, &b.0))
            .map(|chunk| chunk.iter().map(|(case, _)| case).collect()).collect();
        let starts: Vec<usize> = units.iter().scan(0, |at, unit| {
            let start = *at;
            *at += unit.len();
            Some(start)
        }).collect();
        let mut left = outcome::Left { refusals: report.refusal.take().into_iter().collect(), ..outcome::Left::default() };
        let mut attempted = 0;
        let this = &*self;
        schedule::schedule(&units, jobs, &this.exclusive, |unit| this.need(unit), ready, run, |unit, attempts| {
            let start = starts[unit];
            if attempts.iter().any(Option::is_some) {
                left.launched += 1;
            }
            let mut completed = Vec::new();
            let mut go_on = true;
            attempted = start;
            for (offset, attempt) in attempts.into_iter().enumerate() {
                let (case, why) = &cases[start + offset];
                attempted += 1;
                match left.take(db, case, why, attempt, report) {
                    Ok(Some(run)) => completed.push(record::Completed { case, why, run }),
                    Ok(None) => {}
                    Err(()) => {
                        go_on = false;
                        break;
                    }
                }
            }
            if let Err(error) = record::record(this, db, platform, report, completed) {
                left.result = Err(error);
                go_on = false;
            }
            go_on && left.result.is_ok()
        });
        report.pending.extend_from_slice(&cases[attempted..]);
        report.remaining = report.pending.len();
        if !left.refusals.is_empty() {
            report.refusal = Some(left.refusals.join("\n"));
        }
        self.refused += left.refused;
        self.faults.extend(left.faults);
        self.tracer_fault |= left.tracer_fault;
        self.launched += left.launched;
        left.result
    }
}
