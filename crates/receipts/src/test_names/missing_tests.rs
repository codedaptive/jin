use std::collections::BTreeSet;

/// The tests in the earlier list that did not run this time, sorted, each once (item 12).
pub fn missing_tests(earlier: &[String], now: &[String]) -> Vec<String> {
    let now: BTreeSet<&String> = now.iter().collect();
    earlier.iter().filter(|name| !now.contains(name)).collect::<BTreeSet<_>>().into_iter().cloned().collect()
}
