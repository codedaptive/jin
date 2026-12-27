use cjin_cases::TestCase;
use cjin_report::Report;
use cjin_rows::Reason;
use cjin_runner::{MetFault, RunError, RunFault, StopKind, TestRun};
use cjin_store::*;
use crate::Latch;

pub(crate) struct Left {
    pub read_left_out: Vec<(TestCase, String)>,
    pub faults: Faults,
    pub tracer_fault: bool,
    pub launched: usize,
    pub stopped: usize,
    pub stop: std::sync::Arc<crate::stop_met::StopMet>,
    pub result: Result<(), RunFault>,
}

impl Default for Left {
    fn default() -> Self {
        Left {
            read_left_out: Vec::new(), faults: Faults::new(), tracer_fault: false,
            launched: 0, stopped: 0, stop: Default::default(), result: Ok(()),
        }
    }
}

impl Left {
    pub(crate) fn take(&mut self, db: &dyn Store, case: &TestCase, why: &[String], attempt: Option<Result<TestRun, RunError>>,
        report: &mut Report, latch: &Latch) -> Result<Option<TestRun>, ()> {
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
                super::learn_programs(db, case, &programs, latch);
                if !latch.can_write() {
                    pending(report, why.to_vec());
                } else {
                    Self::unseen_every_run(case, &programs, report);
                }
                Ok(None)
            }
            Err(RunError::Unknown { reason, message }) => Ok(Some(Self::unknown(case, reason, &message, report))),
            Err(RunError::FileNotFound { file, message }) => {
                pending(report, vec![message.clone()]);
                Self::finding(report, message);
                let mut fault = cjin_cases::ToolFault::test_file_missing();
                fault.paths.push(file);
                report.add_fault(fault);
                Ok(None)
            }
            Err(RunError::Gone { message }) => {
                Self::finding(report, message);
                Ok(None)
            }
            Err(RunError::Partial(kept)) => Ok(Some(kept.into_iter().next().flatten()
                .filter(|run| run.outcome == "fail")
                .unwrap_or_else(|| Self::unknown(case, Reason::Unclear, "", report)))),
            Err(RunError::Bounded { message, stop, fault, .. }) => {
                pending(report, why.to_vec());
                self.stopped += 1;
                self.met_stop(&message, stop, fault, report);
                Ok(None)
            }
            Err(RunError::NeverStarted { message, stop, fault }) => {
                pending(report, why.to_vec());
                self.met_stop(&message, stop, fault, report);
                Ok(None)
            }
            Err(RunError::Fatal(error)) => {
                pending(report, why.to_vec());
                self.result = Err(RunFault::Failed(error));
                Err(())
            }
            Err(RunError::Pending { message, fault, tracer_fault, tree_changed, retry_on_change, .. }) => {
                if let Some(inputs) = retry_on_change {
                    pending(report, vec![message.clone()]);
                    if latch.can_write() {
                        if let Err(error) = db.save_pending(&case.id, &message, &inputs) {
                            super::mark(latch, "save_pending", error);
                        }
                    }
                } else {
                    pending(report, why.to_vec());
                }
                self.tracer_fault |= tracer_fault;
                if tree_changed {
                    report.keep_first_unkept_line(&message);
                }
                Self::finding(report, message);
                if let Some(fault) = fault {
                    if let Some(tool_fault) = cjin_cases::ToolFault::from_text(&fault) {
                        report.add_fault(tool_fault);
                    }
                    self.faults.insert(case.id.clone(), fault);
                }
                Ok(None)
            }
        }
    }

    fn met_stop(&self, message: &str, stop: StopKind, fault: Option<MetFault>, report: &mut Report) {
        Self::late(fault, report);
        self.stop.record(stop, Some(message));
    }

    pub(crate) fn late(fault: Option<MetFault>, report: &mut Report) {
        if let Some(late) = fault {
            report.add_late_fault(cjin_report::LateFault { fault: late.fault, met: late.met });
        }
    }

    fn finding(report: &mut Report, message: String) {
        if !report.findings.contains(&message) {
            report.findings.push(message);
        }
    }

    fn unknown(case: &TestCase, reason: Reason, message: &str, report: &mut Report) -> TestRun {
        Self::finding(report, format!("unknown test {}", case.id));
        TestRun {
            outcome: "error".into(), reason: Some(reason),
            why: "the runner gave no result for it, so it is an error and never a pass".into(),
            output: message.split_once('\n').map_or(String::new(), |(_, tail)| tail.to_string()),
            duration_ms: 0, rows: vec![], group: None, leftovers: vec![], input_gap: 0,
            untracked: Vec::new(),
        }
    }

    fn unseen_every_run(case: &TestCase, programs: &[String], report: &mut Report) {
        let names: Vec<_> = programs.iter().map(|program| program.rsplit('/').next().unwrap_or(program)).collect();
        let message = format!(
            "{}: each of its runs started a program Jin had not seen ({}), even after rebuilding it under the tracer and \
             running the test again; its reads cannot be told. Make the test start the programs it builds the same way \
             on every run.", case.id, names.join(", ")
        );
        report.pending.push((case.clone(), vec![message.clone()]));
        Self::finding(report, message);
    }
}
