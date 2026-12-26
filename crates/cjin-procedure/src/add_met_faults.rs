use cjin_report::{LateFault, Report};
use cjin_runner::MetFault;
use std::time::Instant;

pub(crate) fn add_met_faults(report: &mut Report, faults: impl IntoIterator<Item = MetFault>, stopped: Option<Instant>) {
    for m in faults {
        if cjin_discovery::met_before_stop(m.met, stopped) {
            report.add_fault(m.fault);
        } else {
            report.add_late_fault(LateFault { fault: m.fault, met: m.met });
            report.add_finding(m.cause);
        }
    }
}
