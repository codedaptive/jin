use crate::flag_unknown::flag_unknown;
use crate::group_status::GroupStatus;
use crate::{RunnerKinds, StoredResult};
use std::cmp::Reverse;
use std::collections::BTreeSet;

pub(crate) fn newest_failures<'a, E>(
    kinds: &RunnerKinds,
    name: &str,
    rows: impl Iterator<Item = (&'a StoredResult, bool)>,
    output: &impl Fn(i64) -> Result<Result<Option<String>, String>, E>,
) -> Result<BTreeSet<*const StoredResult>, E> {
    let mut rows: Vec<_> = rows.filter(|(r, _)| !r.forgotten).collect();
    rows.sort_by_key(|(r, _)| Reverse(r.time));
    let mut newest = None;
    let mut failures = BTreeSet::new();
    for (r, disputed) in rows {
        if newest.is_some_and(|time| r.time < time) {
            break;
        }
        let status = GroupStatus::of(kinds, name, &[(r, false)], output)?;
        if status.has_result {
            if !flag_unknown(r) {
                newest = Some(r.time);
            }
            if status.fails || disputed {
                failures.insert(std::ptr::from_ref(r));
            }
        }
    }
    Ok(failures)
}

#[cfg(test)]
#[path = "newest_failures_tests.rs"]
mod tests;
