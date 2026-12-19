use cjin_cases::ToolFault;
use cjin_report::{FaultLog, Report};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

pub(crate) struct FaultsMet<'a> {
    log: &'a dyn FaultLog,
    folder: String,
    clock: &'a (dyn Fn() -> Duration + Sync),
    seen: Mutex<BTreeSet<(&'static str, String)>>,
}

impl<'a> FaultsMet<'a> {
    pub(crate) fn new(log: &'a dyn FaultLog, folder: &Path, clock: &'a (dyn Fn() -> Duration + Sync)) -> Self {
        Self { log, folder: folder.display().to_string(), clock, seen: Mutex::default() }
    }

    pub(crate) fn met(&self, reason: &str) {
        let tool = match reason {
            "ting-not-ready" | "no-ting" => "ccting",
            _ => "ccjin",
        };
        if self.seen.lock().unwrap_or_else(PoisonError::into_inner).insert((tool, reason.into())) {
            self.log.log(tool, reason, &self.folder, (self.clock)().as_secs_f64() / 60.0);
        }
    }

    pub(crate) fn met_since(&self, faults: &[ToolFault], before: usize) {
        for fault in faults.iter().skip(before) {
            self.met(&fault.reason);
        }
    }

    pub(crate) fn add(&self, report: &mut Report, fault: ToolFault) {
        let before = report.faults.len();
        report.add_fault(fault);
        self.met_since(&report.faults, before);
    }

    pub(crate) fn finish<T>(&self, report: &Report, result: &Result<T, String>) {
        if report.check_deadline.is_some() {
            self.met("check-deadline");
        }
        if let Some(fault) = result.as_ref().err().and_then(|error| ToolFault::from_text(error)) {
            self.met(&fault.reason);
        }
    }
}
