use crate::Ask;
use cjin_cases::{RunnerConfig, ZoneConfig};
use cjin_report::{Report, StopKind};
use std::collections::BTreeSet;

pub fn bound_before_work(present: &[RunnerConfig], zones: &[ZoneConfig], ask: &Ask, reason: &str, report: &mut Report) {
    let roots = match crate::call_scope::call_scope(zones, ask, None) {
        Some(scope) => crate::walked_roots::walked_roots(present, &BTreeSet::new(), &BTreeSet::new(), scope.as_deref()),
        None => {
            report.bound_left_unknown = true;
            Vec::new()
        }
    };
    crate::stop_ending::stop_ending(StopKind::Bound, reason, &roots, 0, 0, false, report);
}
