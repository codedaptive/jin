use super::{fault_tool, FaultMet, FaultsMet};
use cjin_cases::ToolFault;
use std::time::Duration;

pub(crate) fn meet_said(faults: &FaultsMet, text: &str, met: Duration) {
    for line in text.lines() {
        if let Some(fault) = ToolFault::from_text(line.strip_prefix("cjin: ").unwrap_or(line)) {
            faults.meet(FaultMet { tool: fault_tool(&fault.reason), reason: fault.reason, subject: None, met });
        }
    }
}
