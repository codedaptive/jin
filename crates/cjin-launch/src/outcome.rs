use cjin_cases::TestCase;
use cjin_report::Report;
use cjin_runner::{RunError, TestRun};
use cjin_store::*;
use std::sync::OnceLock;

pub(crate) struct Left {
    pub read_left_out: Vec<(TestCase, String)>,
    pub told: fn() -> bool,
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
        Left {
            read_left_out: Vec::new(), told: cjin_runner::stop_requested, refusals: Vec::new(), refused: 0,
            faults: Faults::new(), tracer_fault: false, launched: 0, stopped: 0, result: Ok(()),
        }
    }
}

impl Left {
    pub(crate) fn take(&mut self, db: &dyn Store, case: &TestCase, why: &[String], attempt: Option<Result<TestRun, RunError>>,
        report: &mut Report, unusable: &OnceLock<String>) -> Result<Option<TestRun>, ()> {
        let pending = |report: &mut Report, why: Vec<String>| report.pending.push((case.clone(), why));
        let Some(attempt) = attempt else {
            pending(report, why.to_vec());
            return Ok(None);
        };
        match attempt {
            Ok(run) => Ok(Some(run)),
            Err(RunError::LeftOut(path)) => {
                self.read_left_out.push((case.clone(), path));
                Ok(None)
            }
            Err(RunError::Learned(programs)) => {
                super::learn_programs(db, case, &programs, unusable);
                if unusable.get().is_some() {
                    pending(report, why.to_vec());
                } else {
                    self.refuse_learned(case, &programs, report);
                }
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
                self.ended(case, why, message, report);
                Ok(None)
            }
            Err(RunError::Fatal(message)) if (self.told)() && cjin_runner::ended_by_stop(&message) => {
                self.ended(case, why, message, report);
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
                    if unusable.get().is_none() {
                        if let Err(error) = db.save_pending(&case.id, &message, &inputs) {
                            super::mark(unusable, "save_pending", error);
                        }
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
                Ok(None)
            }
        }
    }

    fn ended(&mut self, case: &TestCase, why: &[String], message: String, report: &mut Report) {
        report.pending.push((case.clone(), why.to_vec()));
        if !report.findings.contains(&message) {
            report.findings.push(message);
        }
        self.stopped += 1;
    }

    fn refuse_learned(&mut self, case: &TestCase, programs: &[String], report: &mut Report) {
        let names: Vec<_> = programs.iter().map(|program| program.rsplit('/').next().unwrap_or(program)).collect();
        let message = format!(
            "{}: each of its runs started a program Jin had not seen ({}), even after rebuilding it under the tracer and \
             running the test again; its reads cannot be told. Make the test start the programs it builds the same way \
             on every run.", case.id, names.join(", ")
        );
        report.pending.push((case.clone(), vec![message.clone()]));
        report.findings.push(message.clone());
        self.refused += 1;
        self.refusals.push(message);
    }
}
