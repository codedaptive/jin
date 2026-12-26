use crate::group_status::GroupStatus;
use crate::joins_dispute::joins_dispute;
use crate::StoredResult;
use std::collections::BTreeSet;

pub(crate) fn unread_disputes<'a, E>(
    results: &'a [StoredResult],
    output: &impl Fn(&str) -> Result<Result<Option<String>, String>, E>,
) -> Result<BTreeSet<&'a String>, E> {
    let keys: BTreeSet<_> = results.iter().filter(|r| r.unread.is_some() && joins_dispute(r)).map(|r| &r.key).collect();
    let mut disputes = BTreeSet::new();
    for key in keys {
        let rows: Vec<_> = results.iter().filter(|r| r.key == *key && joins_dispute(r)).map(|r| (r, false)).collect();
        if GroupStatus::of(&rows, output)?.disputed {
            disputes.insert(key);
        }
    }
    Ok(disputes)
}

#[cfg(test)]
#[path = "unread_disputes_tests.rs"]
mod tests;
