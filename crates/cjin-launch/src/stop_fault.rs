use cjin_report::{LateFault, Report};
use cjin_runner::{MetFault, StopKind};
use std::time::Instant;

pub(crate) fn stop_fault(
    fault: Option<MetFault>, stop: StopKind, bound: Option<Instant>, stop_at: Option<Instant>,
    report: &mut Report,
) {
    let Some(fault) = fault else { return };
    report.add_finding(fault.cause.clone());
    if super::on_time::on_time(fault.met, stop, bound, stop_at) {
        report.add_fault(fault.fault);
    } else {
        report.add_late_fault(LateFault { fault: fault.fault, met: fault.met });
    }
}

#[cfg(test)]
#[path = "stop_fault_tests.rs"]
mod tests;
