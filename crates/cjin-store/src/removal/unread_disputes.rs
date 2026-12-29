use crate::removal::group_status::GroupStatus;
use crate::removal::joins_dispute::joins_dispute;
use crate::{RunnerKinds, StoredResult};
use std::collections::BTreeSet;

pub(crate) fn unread_disputes<'a, E>(
    kinds: &RunnerKinds,
    name: &str,
    results: &'a [StoredResult],
    output: &impl Fn(i64) -> Result<Result<Option<String>, String>, E>,
) -> Result<BTreeSet<&'a String>, E> {
    let keys: BTreeSet<_> = results.iter().filter(|r| r.unread.is_some() && joins_dispute(r)).map(|r| &r.key).collect();
    let mut disputes = BTreeSet::new();
    for key in keys {
        let rows: Vec<_> = results.iter().filter(|r| r.key == *key && joins_dispute(r)).map(|r| (r, false)).collect();
        if GroupStatus::of(kinds, name, &rows, output)?.disputed {
            disputes.insert(key);
        }
    }
    Ok(disputes)
}

#[cfg(test)]
#[path = "unread_disputes_tests.rs"]
mod tests;
