use cjin_report::{LateFault, Report};
use cjin_runner::MetFault;
use std::time::Instant;

pub(crate) fn add_met_faults(report: &mut Report, faults: impl IntoIterator<Item = MetFault>, stopped: Option<Instant>) {
    let faults: Vec<_> = faults.into_iter().collect();
    for m in cjin_runner::met_in_order(&faults) {
        if cjin_discovery::met_before_stop(m.met, stopped) {
            report.add_fault(m.fault.clone());
        } else {
            report.add_late_fault(LateFault { fault: m.fault.clone(), met: m.met });
        }
        report.add_finding(m.cause.clone());
    }
}
