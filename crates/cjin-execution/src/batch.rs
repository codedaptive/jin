//! Running the planned tests one at a time.

use cjin_cases::TestCase;
use cjin_diff::registration_key;
use cjin_report::{Ran, Report};
use cjin_runner::{RunError, TestRun};
use cjin_store::*;

/// Local problems have no result id, registration or import graph.
#[derive(Default)]
pub struct Batch {
    pub imports: ImportsByTest,
    pub faults: Faults,
    pub tracer_fault: bool,
}

impl Batch {
    /// Commit each complete run independently. Never launch another test after an input changed.
    /// The caller supplies the runner and checks the wall before each launch.
    pub fn run(
        &mut self,
        db: &dyn Store,
        platform: &str,
        cases: &[(TestCase, Vec<String>)],
        report: &mut Report,
        mut ready: impl FnMut() -> bool,
        mut run: impl FnMut(&TestCase) -> Result<TestRun, RunError>,
    ) -> Result<(), String> {
        let mut remaining = cases.iter();
        let mut result = Ok(());
        while let Some((case, why)) = remaining.next() {
            if !ready() {
                report.pending.push((case.clone(), why.clone()));
                break;
            }
            let run = match run(case) {
                Ok(run) => run,
                Err(RunError::Fatal(error)) => {
                    report.pending.push((case.clone(), why.clone()));
                    result = Err(error);
                    break;
                }
                Err(RunError::Pending {
                    message,
                    tracer_fault,
                    tree_changed,
                }) => {
                    report.pending.push((case.clone(), why.clone()));
                    self.tracer_fault |= tracer_fault;
                    self.faults.insert(case.id.clone(), message);
                    if tree_changed {
                        break;
                    }
                    continue;
                }
            };
            let result_id = record(db, case, &run, platform)?;
            let seconds = run.duration_ms as f64 / 1000.0;
            if !run.imports.is_empty() {
                self.imports.insert(case.id.clone(), run.imports);
            }
            report.ran.push(Ran {
                case: case.clone(),
                outcome: run.outcome,
                why_error: run.why,
                seconds,
                result_id,
                output: run.output,
                rows: run
                    .rows
                    .iter()
                    .cloned()
                    .chain(run.group.iter().flat_map(|g| g.2.iter().cloned()))
                    .collect(),
                why: why.clone(),
                duration_ms: run.duration_ms,
            });
        }
        report.pending.extend(remaining.cloned());
        report.remaining = report.pending.len();
        if !self.faults.is_empty() {
            report.refusal = Some(self.faults.values().cloned().collect::<Vec<_>>().join("\n"));
        }
        result
    }
}

/// Records the run and, for an error, a finding.
fn record(db: &dyn Store, case: &TestCase, run: &TestRun, platform: &str) -> Result<String, String> {
    let key = registration_key(&run.rows);
    let saved = SavedRun {
        test: &case.id,
        key: &key,
        rows: &run.rows,
        imports: &run.imports,
        duration_ms: run.duration_ms,
        platform,
        outcome: &run.outcome,
        output: &run.output,
        caller: "cjin",
        group: run.group.as_ref().map(|(n, h, m)| (n.as_str(), h.as_str(), m.as_slice())),
    };
    let id = db.save_run(&saved)?;
    let file = vec![case.file()];
    if run.outcome == "error" {
        db.save_finding("error", &case.id, &file, &format!("{}: {}", case.id, run.why))?;
    }
    Ok(id)
}
