use crate::group_status::GroupStatus;
use crate::StoredResult;
use std::cmp::Reverse;
use std::collections::BTreeSet;

pub(crate) fn newest_failures<'a, E>(
    rows: impl Iterator<Item = (&'a StoredResult, bool)>,
    output: &impl Fn(&str) -> Result<Result<Option<String>, String>, E>,
) -> Result<BTreeSet<&'a String>, E> {
    let mut rows: Vec<_> = rows.filter(|(r, _)| !r.forgotten).collect();
    rows.sort_by_key(|(r, _)| Reverse(r.time));
    let mut newest = None;
    let mut failures = BTreeSet::new();
    for (r, disputed) in rows {
        if newest.is_some_and(|time| r.time < time) {
            break;
        }
        let status = GroupStatus::of(&[(r, false)], output)?;
        if status.has_result {
            newest = Some(r.time);
            if status.fails || disputed {
                failures.insert(&r.id);
            }
        }
    }
    Ok(failures)
}

#[cfg(test)]
#[path = "newest_failures_tests.rs"]
mod tests;
