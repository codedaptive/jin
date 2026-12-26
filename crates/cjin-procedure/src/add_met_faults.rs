use cjin_report::{LateFault, Report};
use cjin_runner::MetFault;
use std::time::Instant;

pub(crate) fn add_met_faults(report: &mut Report, faults: impl IntoIterator<Item = MetFault>, stopped: Option<Instant>) {
    for m in faults {
        match stopped {
            Some(s) if m.met >= s => {
                report.add_late_fault(LateFault { fault: m.fault, met: m.met });
                report.add_finding(m.cause);
            }
            _ => report.add_fault(m.fault),
        }
    }
}
