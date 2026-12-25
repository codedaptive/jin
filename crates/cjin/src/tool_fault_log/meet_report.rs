use super::{fault_tool, meet_said, FaultMet, FaultsMet};
use cjin_report::Report;
use std::time::Duration;

pub(crate) fn meet_report(faults: &FaultsMet, report: &Report, now: Duration) {
    for fault in &report.faults {
        faults.meet(FaultMet {
            tool: fault_tool(&fault.reason),
            reason: fault.reason.clone(),
            subject: None,
            met: now,
        });
    }
    for path in &report.slower_paths {
        faults.meet(FaultMet {
            tool: path.reason.tool(),
            reason: path.reason.word().into(),
            subject: None,
            met: path.met,
        });
    }
    for text in report.refusal.iter().chain(&report.findings) {
        meet_said(faults, text, now);
    }
}
