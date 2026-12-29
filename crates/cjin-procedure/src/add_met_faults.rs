use crate::nothing_run::nothing_run;
use cjin_cases::{STORE_NOT_READY, STORE_NOT_READY_NOT_KEPT};
use cjin_report::{LateFault, Report};
use cjin_runner::MetFault;
use std::time::Instant;

pub(crate) fn add_met_faults(
    report: &mut Report, faults: impl IntoIterator<Item = MetFault>, stopped: Option<Instant>, _launched: bool,
) {
    let faults: Vec<_> = faults.into_iter().collect();
    for mut m in cjin_runner::met_in_order(&faults).into_iter().cloned() {
        if m.fault.reason == STORE_NOT_READY {
            let reason = cjin_store::Unusable::of(&m.cause).map_or(m.cause, |u| u.reason);
            m.cause = if report.saveable_work() {
                report.complete_ending(Some(false));
                format!("{STORE_NOT_READY_NOT_KEPT}{reason}")
            } else {
                nothing_run(&reason)
            };
        }
        if cjin_discovery::met_before_stop(m.met, stopped) {
            report.add_fault(m.fault.clone());
        } else {
            report.add_late_fault(LateFault { fault: m.fault.clone(), met: m.met });
        }
        report.add_finding(m.cause.clone());
    }
}
