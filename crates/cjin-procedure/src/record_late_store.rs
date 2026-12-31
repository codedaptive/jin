use crate::nothing_run::nothing_run;
use cjin_discovery::MissingStore;
use cjin_report::{LateFault, Report};
use std::time::Instant;

pub(crate) fn record_late_store(missing: &MissingStore, met: Instant, report: &mut Report) {
    report.add_late_fault(LateFault { fault: cjin_cases::ToolFault::store_not_ready(), met });
    if let Some(reason) = missing.unusable_reason() {
        report.add_finding(nothing_run(&reason));
    }
}
