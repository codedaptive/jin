use cjin_cases::TestCase;
use std::collections::BTreeMap;
use std::time::Duration;

pub fn need_of(durations: &BTreeMap<String, i64>, cases: &[&TestCase]) -> Duration {
    let ms: i64 = cases.iter().map(|case| durations.get(&case.id).copied().unwrap_or(0)).sum();
    Duration::from_millis(ms.max(0) as u64)
}

#[cfg(test)]
#[path = "need_of_tests.rs"]
mod tests;
