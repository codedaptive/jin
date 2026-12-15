//! Record completed tests in plan order.
mod record;
mod schedule;
mod files;

use cjin_cases::TestCase;
use cjin_rows::registration_key;
use cjin_report::{Ran, Report};
use cjin_runner::{RunError, TestRun};
use cjin_store::*;

/// Local problems have no result id, registration or import graph.
#[derive(Default)]
pub struct Batch {
    /// Actual source paths for harnesses whose stable ids name a target.
    pub files: std::collections::BTreeMap<String, String>,
    /// Test files whose cases are isolated by configuration.
    pub per_case: std::collections::BTreeSet<String>,
    /// Earlier file observations with divergent inputs.
    pub candidates: std::collections::BTreeSet<String>,
    /// Tests that need the worker pool to themselves for nested builds.
    pub exclusive: std::collections::BTreeSet<String>,
    pub imports: ImportsByTest,
    pub refused: usize,
    pub faults: Faults,
    pub tracer_fault: bool,
}

impl Batch {
    /// Commit the completed prefix after the workers stop. Never launch another test after an input changed.
    /// The caller supplies the runner and checks the wall before each launch.
    pub fn run(
        &mut self,
        db: &dyn Store,
        platform: &str,
        cases: &[(TestCase, Vec<String>)],
        report: &mut Report,
        jobs: usize,
        ready: impl FnMut() -> bool + Send,
        run: impl Fn(&[&TestCase]) -> Result<Vec<TestRun>, RunError> + Sync,
    ) -> Result<(), String> {
        let mut completed = Vec::new();
        let mut attempted = 0;
        let mut refusals: Vec<_> = report.refusal.take().into_iter().collect();
        let mut result = Ok(());
        let units = cases.chunk_by(|a, b| self.together(&a.0, &b.0))
            .map(|chunk| chunk.iter().map(|(case, _)| case).collect()).collect::<Vec<_>>();
        schedule::schedule(&units, jobs, &self.exclusive, ready, run, |index, attempt| {
            let (case, why) = &cases[index];
            attempted += 1;
            let Some(attempt) = attempt else {
                report.pending.push((case.clone(), why.clone()));
                return true;
            };
            let run = match attempt {
                Ok(run) => run,
                Err(RunError::Learned(programs)) => {
                    let mut messages = Vec::new();
                    for program in programs {
                        if let Err(error) = db.learn_program(&case.id, &program) {
                            report.pending.push((case.clone(), why.clone()));
                            result = Err(error);
                            return false;
                        }
                        let name = program.rsplit('/').next().unwrap();
                        messages.push(format!("program {name} is now built under the tracer; prove again"));
                    }
                    for message in &messages {
                        report.findings.push(format!("{}: {message}", case.id));
                    }
                    report.pending.push((case.clone(), messages));
                    return true;
                }
                Err(RunError::Fatal(error)) => {
                    report.pending.push((case.clone(), why.clone()));
                    result = Err(error);
                    return false;
                }
                Err(RunError::Pending {
                    message,
                    fault,
                    tracer_fault,
                    tree_changed,
                    retry_on_change,
                }) => {
                    if let Some(inputs) = retry_on_change {
                        report.pending.push((case.clone(), vec![message.clone()]));
                        result = db.save_pending(&case.id, &message, &inputs);
                    } else {
                        report.pending.push((case.clone(), why.clone()));
                    }
                    self.tracer_fault |= tracer_fault;
                    self.refused += 1;
                    refusals.push(message);
                    if let Some(fault) = fault {
                        self.faults.insert(case.id.clone(), fault);
                    }
                    return !tree_changed && result.is_ok();
                }
            };
            completed.push(record::Completed { case, why, run });
            true
        });
        let publication = record::record(self, db, platform, report, completed);
        report.pending.extend_from_slice(&cases[attempted..]);
        report.remaining = report.pending.len();
        if !refusals.is_empty() {
            report.refusal = Some(refusals.join("\n"));
        }
        publication.and(result)
    }
}
