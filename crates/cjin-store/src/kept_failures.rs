use crate::flag_unknown::flag_unknown;
use crate::group_status::GroupStatus;
use crate::joins_dispute::joins_dispute;
use crate::known_outcome::known_outcome;
use crate::newest_failures::newest_failures;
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
        let disputed = if flag_unknown(r) && !r.key.is_empty() {
            let code: Vec<_> = results.iter().filter(|other| other.key == r.key && joins_dispute(other))
                .chain([r]).map(|r| (r, false)).collect();
            GroupStatus::of(kinds, name, &code, output)?.disputed
        } else {
            joins_dispute(r) && disputes.contains(&r.key)
        };
        rows.push((r, disputed));
    }
    let mut failures = newest_failures(kinds, name, rows.iter().copied(), output)?;
    failures.extend(newest_failures(kinds, name, rows.into_iter().filter(|(r, _)| !flag_unknown(r)), output)?);
    Ok(failures)
}

#[cfg(test)]
#[path = "kept_failures_tests.rs"]
mod tests;
