use crate::MetFault;
use std::collections::HashSet;

pub fn met_in_order(faults: &[MetFault]) -> Vec<&MetFault> {
    let mut ordered: Vec<_> = faults.iter().collect();
    ordered.sort_by_key(|m| (m.met, m.fault.reason != cjin_cases::NO_TEMP_FOLDER));
    let mut seen = HashSet::new();
    ordered.retain(|m| seen.insert(m.fault.error(&m.cause)));
    ordered
}

#[cfg(test)]
#[path = "met_in_order_tests.rs"]
mod tests;
