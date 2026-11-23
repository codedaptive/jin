use std::collections::BTreeSet;

use crate::scrub::scrub_test_name;

/// The tests in the earlier list that did not run this time, sorted, each once (item 12). Both lists are compared as
/// stored: each name goes through `scrub_test_name`, and the gone names come back in that form.
pub fn missing_tests(earlier: &[String], now: &[String]) -> Vec<String> {
    let now: BTreeSet<String> = now.iter().map(|name| scrub_test_name(name)).collect();
    earlier
        .iter()
        .map(|name| scrub_test_name(name))
        .filter(|name| !now.contains(name))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}
