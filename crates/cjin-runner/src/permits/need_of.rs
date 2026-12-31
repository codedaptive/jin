use cjin_cases::TestCase;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

pub fn need_of(
    durations: &BTreeMap<String, i64>,
    file_durations: &BTreeMap<String, i64>,
    files: &BTreeMap<String, String>,
    cases: &[&TestCase],
) -> Duration {
    let own = cases.iter().filter_map(|case| durations.get(&case.id));
    let selected: BTreeSet<&String> = cases.iter().filter_map(|case| files.get(&case.id)).collect();
    let unowned = selected.into_iter().filter_map(|file| file_durations.get(file));
    let ms = own.chain(unowned).fold(0_i64, |sum, ms| sum.saturating_add(*ms));
    Duration::from_millis(ms.max(0) as u64)
}

#[cfg(test)]
#[path = "need_of_tests.rs"]
mod tests;
