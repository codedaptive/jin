use crate::nothing_run::nothing_run;
use crate::store_met_late::store_met_late;
use crate::store_not_ready::store_not_ready;
use cjin_discovery::MissingStore;
use cjin_report::{LateFault, Report};
use cjin_store::History;
use std::time::{Duration, Instant};

pub(crate) fn store_leaves_ending(missing: &MissingStore, now: Duration, end: Option<Instant>, report: &mut Report) -> bool {
    if missing.save_failed() {
        return false;
    }
    if missing.read_budget_passed() {
        return true;
    }
    let Some(met) = missing.unusable_at().and_then(|latched| store_met_late(latched, now, Instant::now(), end)) else { return false };
    report.add_late_fault(LateFault { fault: store_not_ready(), met });
    if let Some(cause) = missing.unusable_reason().map(|reason| nothing_run(&reason)) {
        if !report.findings.contains(&cause) {
            report.findings.push(cause);
        }
    }
    true
}
