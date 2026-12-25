use crate::{RecordTime, SKIPPED, StoredResult};
use std::collections::BTreeSet;

pub(crate) fn emptied(
    kept: &[&StoredResult],
    failing: &BTreeSet<&String>,
    time_of: impl Fn(&StoredResult) -> RecordTime,
) -> BTreeSet<String> {
    let newest_of = |outcome: &str| {
        kept.iter().filter(|r| r.outcome == outcome && !r.forgotten).map(|r| time_of(r)).max()
    };
    let (newest_pass, newest_skip) = (newest_of("pass"), newest_of(SKIPPED));
    kept.iter()
        .filter(|r| match r.outcome.as_str() {
            "pass" => !failing.contains(&r.key) && Some(time_of(r)) != newest_pass,
            SKIPPED => Some(time_of(r)) != newest_skip,
            _ => false,
        })
        .map(|r| r.id.clone()).collect()
}

#[cfg(test)]
#[path = "emptied_tests.rs"]
mod tests;
