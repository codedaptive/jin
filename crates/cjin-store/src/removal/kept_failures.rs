use crate::removal::joins_dispute::joins_dispute;
use crate::known_outcome;
use crate::removal::newest_failures::newest_failures;
use crate::{RecordTime, RunnerKinds, StoredResult};
use std::collections::BTreeSet;

pub(crate) fn kept_failures<E>(
    kinds: &RunnerKinds,
    name: &str,
    results: &[StoredResult],
    disputes: &BTreeSet<&String>,
    output: &impl Fn(i64) -> Result<Result<Option<String>, String>, E>,
) -> Result<BTreeSet<*const StoredResult>, E> {
    let mut rows = Vec::new();
    for r in results {
        if r.unread.is_some() && (r.time == RecordTime::Unreadable || !known_outcome(&r.outcome)) {
            continue;
        }
        let disputed = joins_dispute(r) && disputes.contains(&r.key);
        rows.push((r, disputed));
    }
    newest_failures(kinds, name, rows.into_iter(), output)
}

#[cfg(test)]
#[path = "kept_failures_tests.rs"]
mod tests;
