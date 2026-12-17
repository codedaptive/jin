//! What one test's attempt leaves: a run to save, a test left pending, or a stop.
use cjin_cases::TestCase;
use cjin_report::Report;
use cjin_runner::{RunError, TestRun};
use cjin_store::*;

/// What the launches gathered besides the runs: the refusal messages, how many were refused, the faults, whether the
/// tracer failed, how many file runs were started, and the first infrastructure failure.
pub(crate) struct Left {
    pub refusals: Vec<String>,
    pub refused: usize,
    pub faults: Faults,
    pub tracer_fault: bool,
    pub launched: usize,
    pub stopped: usize,
    pub result: Result<(), String>,
}

impl Default for Left {
    fn default() -> Self {
        Left { refusals: Vec::new(), refused: 0, faults: Faults::new(), tracer_fault: false, launched: 0, stopped: 0, result: Ok(()) }
    }
}

impl Left {
    /// The run of `case` to save, or None when it is left pending (not launched, or refused: a program it starts was
    /// still new after `relearn`); Err(()) when an infrastructure failure stops every launch, kept in `result`.
    pub(crate) fn take(&mut self, db: &dyn Store, case: &TestCase, why: &[String], attempt: Option<Result<TestRun, RunError>>,
        report: &mut Report) -> Result<Option<TestRun>, ()> {
        let pending = |report: &mut Report, why: Vec<String>| report.pending.push((case.clone(), why));
        let Some(attempt) = attempt else {
            pending(report, why.to_vec());
            return Ok(None);
        };
        match attempt {
            Ok(run) => Ok(Some(run)),
            Err(RunError::Learned(programs)) => {
                let mut names = Vec::new();
                for program in programs {
                    if let Err(error) = db.learn_program(&case.id, &program) {
                        pending(report, why.to_vec());
                        self.result = Err(error);
                        return Err(());
                    }
                    names.push(program.rsplit('/').next().unwrap_or(&program).to_string());
                }
                let message = format!(
                    "{}: each of its runs started a program Jin had not seen ({}), even after rebuilding it under the tracer and \
                     running the test again; its reads cannot be told. Make the test start the programs it builds the same way \
                     on every run.", case.id, names.join(", ")
                );
                pending(report, vec![message.clone()]);
                report.findings.push(message.clone());
                self.refused += 1;
                self.refusals.push(message);
                Ok(None)
            }
            Err(RunError::Partial(_)) => {
                let message = format!("unknown test {}", case.id);
                pending(report, why.to_vec());
                self.refused += 1;
                self.refusals.push(message);
                Ok(None)
            }
            Err(RunError::Bounded { message, .. }) => {
                pending(report, why.to_vec());
                if !report.findings.contains(&message) {
                    report.findings.push(message);
                }
                self.stopped += 1;
                Ok(None)
            }
            Err(RunError::Fatal(error)) => {
                pending(report, why.to_vec());
                self.result = Err(error);
                Err(())
            }
            Err(RunError::Pending { message, fault, tracer_fault, retry_on_change, .. }) => {
                if let Some(inputs) = retry_on_change {
                    pending(report, vec![message.clone()]);
                    if let Err(error) = db.save_pending(&case.id, &message, &inputs) {
                        self.result = Err(error);
                    }
                } else {
                    pending(report, why.to_vec());
                }
                self.tracer_fault |= tracer_fault;
                self.refused += 1;
                self.refusals.push(message);
                if let Some(fault) = fault {
                    self.faults.insert(case.id.clone(), fault);
                }
                if self.result.is_err() { Err(()) } else { Ok(None) }
            }
        }
    }
}
