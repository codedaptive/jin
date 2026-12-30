use cjin_cases::TestCase;
use cjin_report::Report;
use cjin_rows::Reason;
use cjin_runner::{Ending, MetFault, RunError, StopKind, TestRun};
use cjin_store::*;
use crate::WriteGate;
use std::{collections::BTreeMap, sync::{Arc, Mutex, PoisonError}, time::{Instant, SystemTime}};
type Times = (SystemTime, Instant, SystemTime, Instant);

pub(crate) struct Left {
    pub read_left_out: Vec<(TestCase, String, Instant)>,
    pub faults: Faults,
    pub pending_faults: Vec<MetFault>,
    pub tracer_fault: bool,
    pub stopped: usize,
    pub stop: std::sync::Arc<crate::stop_met::StopMet>,
    pub build_failed: Option<String>,
    pub result: Result<(), crate::failure::Failure>,
    pub scoped: Vec<crate::failure::Failure>,
    pub returned: Arc<Mutex<BTreeMap<String, Instant>>>,
    pub missing_times: Arc<Mutex<BTreeMap<usize, Times>>>,
}

impl Default for Left {
    fn default() -> Self {
        Left {
            read_left_out: Vec::new(), faults: Faults::new(), pending_faults: Vec::new(), tracer_fault: false,
            stopped: 0, stop: Default::default(), build_failed: None, result: Ok(()),
            scoped: Vec::new(), returned: Default::default(), missing_times: Default::default(),
        }
    }
}

impl Left {
    pub(crate) fn take(&mut self, db: &dyn Store, case: &TestCase, why: &[String], attempt: Option<Result<TestRun, RunError>>,
        report: &mut Report, (latch, permit): WriteGate<'_>) -> Result<Option<TestRun>, ()> {
        let pending = |report: &mut Report, why: Vec<String>| report.pending.push((case.clone(), why));
        let Some(attempt) = attempt else { pending(report, why.to_vec()); return Ok(None); };
        match attempt {
            Ok(mut run) => {
                Self::rank(report, run.fault.take());
                Ok(Some(run))
            }
            Err(RunError { ending: Ending::Unfinished { message }, faults, .. }) => {
                pending(report, vec![message.clone()]);
                Self::finding(report, message);
                Self::rank(report, faults.into_iter().next());
                Ok(None)
            }
            Err(RunError { ending: Ending::LeftOut(path, at), .. }) => {
                self.read_left_out.push((case.clone(), path, at));
                Ok(None)
            }
            Err(RunError { ending: Ending::Learned(programs), .. }) => {
                super::learn_programs::learn_programs(db, case, &programs, (latch, permit));
                if latch.can_write(permit) { Self::unseen_every_run(case, &programs, report); }
                else { pending(report, why.to_vec()); }
                Ok(None)
            }
            Err(RunError { ending: Ending::Unknown { reason, message }, .. }) => Ok(self.unknown(case, why, reason, &message, report)),
            Err(RunError { ending: Ending::FileNotFound { file, message }, .. }) => {
                pending(report, vec![message.clone()]);
                Self::finding(report, message);
                let mut fault = cjin_cases::ToolFault::test_file_missing();
                fault.paths.push(file);
                report.add_fault(fault);
                Ok(None)
            }
            Err(RunError { ending: Ending::Gone { message }, .. }) => { Self::finding(report, message); Ok(None) }
            Err(RunError { ending: Ending::Partial, kept, .. }) => Ok(kept.into_iter().next().flatten()
                .filter(|run| run.outcome == "fail").or_else(|| self.unknown(case, why, Reason::Unclear, "", report))),
            Err(RunError { ending: Ending::NotStarted { .. }, .. }) => { pending(report, why.to_vec()); Ok(None) }
            Err(RunError { ending: Ending::Bounded { message, stop }, faults, .. }) => {
                pending(report, why.to_vec());
                self.stopped += 1;
                self.met_stop(&message, stop, faults.into_iter().next(), report);
                Ok(None)
            }
            Err(RunError { ending: Ending::NeverStarted { message, stop }, faults, .. }) => {
                pending(report, why.to_vec());
                self.met_stop(&message, stop, faults.into_iter().next(), report);
                Ok(None)
            }
            Err(error @ RunError { ending: Ending::Fatal(_), .. }) => {
                let run = error.kept.first().cloned().flatten();
                if run.is_none() { pending(report, why.to_vec()); }
                let result = self.take_fatal(case, error, report);
                if run.is_some() { Ok(run) } else { result }
            }
            Err(RunError { ending: Ending::Pending { message, fault, tracer_fault, unkept, retry_on_change, .. }, kept, faults, .. }) => {
                let mut run = kept.into_iter().next().flatten();
                if let Some(inputs) = retry_on_change.filter(|_| run.is_none()) {
                    pending(report, vec![message.clone()]);
                    if latch.can_write(permit) {
                        if let Err(error) = db.save_pending(&case.id, &message, &inputs) {
                            super::mark(latch, permit, "save_pending", error);
                        }
                    }
                } else if run.is_none() { pending(report, why.to_vec()); }
                self.tracer_fault |= tracer_fault;
                if unkept.is_none() && !faults.iter().any(|m| m.cause == message) { Self::finding(report, message); }
                self.pending_faults.extend(faults);
                if let Some(fault) = fault {
                    if let Some(tool_fault) = cjin_cases::ToolFault::from_text(&fault) { report.add_fault(tool_fault); }
                    self.faults.insert(case.id.clone(), fault);
                }
                Self::rank(report, run.as_mut().and_then(|run| run.fault.take()));
                Ok(run)
            }
        }
    }

    fn met_stop(&self, message: &str, stop: StopKind, fault: Option<MetFault>, report: &mut Report) {
        super::stop_fault::stop_fault(fault, stop, cjin_runner::deadline(), cjin_runner::stop_requested_at(), report);
        self.stop.record(stop, Some(message));
    }

    pub(crate) fn late(fault: Option<MetFault>, report: &mut Report) {
        if let Some(late) = fault {
            report.add_late_fault(cjin_report::LateFault { fault: late.fault, met: late.met });
        }
    }

    fn rank(report: &mut Report, fault: Option<MetFault>) {
        if let Some(met) = fault {
            report.add_fault(met.fault);
            Self::finding(report, met.cause);
        }
    }

    pub(super) fn finding(report: &mut Report, message: String) {
        if !report.findings.contains(&message) { report.findings.push(message); }
    }

    pub(crate) fn occurrence(case: &TestCase) -> usize { std::ptr::from_ref(case).addr() }

    fn unknown(&self, case: &TestCase, why: &[String], reason: Reason, message: &str, report: &mut Report) -> Option<TestRun> {
        Self::finding(report, format!("unknown test {}", case.id));
        let Some((started, started_monotonic, ended_at, ended_monotonic)) = self.missing_times.lock().unwrap_or_else(PoisonError::into_inner)
            .remove(&Self::occurrence(case)) else { report.pending.push((case.clone(), why.to_vec())); return None; };
        Some(TestRun {
            started, started_monotonic, ended_at, ended_monotonic, evidence: Default::default(), build_records: Default::default(),
            outcome: "error".into(), reason: Some(reason),
            why: "the runner gave no result for it, so it is an error and never a pass".into(),
            output: cjin_runner::UnknownMessage::output(message).to_string(),
            duration_ms: None, file_duration_ms: None, rows: vec![], group: None, leftovers: vec![], input_gap: 0,
            untracked: Vec::new(), fault: None,
        })
    }
}
