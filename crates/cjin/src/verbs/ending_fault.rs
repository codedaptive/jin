use cjin_cases::ToolFault;
use cjin_runner::MetFault;
use std::time::Instant;

pub(super) fn ending_fault<'a>(met: &[&'a MetFault], root_at: Option<Instant>) -> Option<&'a MetFault> {
    let incomplete = ToolFault::listing_incomplete().reason;
    for &fault in met {
        if root_at.is_some_and(|at| fault.met >= at) {
            return None;
        }
        if fault.fault.reason != incomplete {
            return Some(fault);
        }
    }
    met.first().copied().filter(|_| root_at.is_none())
}
