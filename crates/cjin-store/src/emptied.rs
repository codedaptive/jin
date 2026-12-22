use crate::{SKIPPED, StoredResult};
use std::collections::BTreeSet;

pub(crate) fn emptied(kept: &[&StoredResult], failing: &BTreeSet<&String>) -> BTreeSet<String> {
    let newest_of = |outcome: &str| {
        kept.iter().filter(|r| r.outcome == outcome && !r.forgotten).map(|r| r.time).max()
    };
    let (newest_pass, newest_skip) = (newest_of("pass"), newest_of(SKIPPED));
    kept.iter()
        .filter(|r| match r.outcome.as_str() {
            "pass" => !failing.contains(&r.key) && Some(r.time) != newest_pass,
            SKIPPED => Some(r.time) != newest_skip,
            _ => false,
        })
        .map(|r| r.id.clone()).collect()
}

#[cfg(test)]
#[path = "emptied_tests.rs"]
mod tests;
