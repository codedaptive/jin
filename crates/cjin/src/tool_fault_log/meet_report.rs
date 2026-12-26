use super::{fault_tool, meet_said, FaultMet, FaultsMet};
use cjin_report::Report;
use std::time::{Duration, Instant};

pub(crate) fn meet_report(faults: &FaultsMet, report: &Report, now: Duration, started: Instant) {
    for fault in &report.faults {
        let late = report.late_faults.iter().find(|late| late.fault.reason == fault.reason);
        faults.meet(FaultMet {
            tool: fault_tool(&fault.reason),
            reason: fault.reason.clone(),
            subject: None,
            met: late.map_or(now, |late| late.met.saturating_duration_since(started)),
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
