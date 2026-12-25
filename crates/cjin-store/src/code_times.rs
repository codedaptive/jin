use crate::{RecordTime, StoredResult};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn code_times<'a>(
    codes: &'a [(String, RecordTime)],
    groups: &BTreeMap<&String, Vec<(&StoredResult, bool)>>,
    unread: &BTreeSet<&String>,
) -> BTreeMap<&'a String, RecordTime> {
    codes.iter().filter_map(|(key, registered)| {
        let Some(rows) = groups.get(key) else {
            return (!unread.contains(key)).then_some((key, *registered));
        };
        if !rows.iter().any(|(r, older)| !older && !r.forgotten) {
            return None;
        }
        let newest = rows.iter().map(|(r, _)| r.time).max();
        let standing = rows.iter().filter(|(r, _)| !r.forgotten).map(|(r, _)| r.time).max()?;
        Some((key, if newest == Some(standing) { *registered } else { standing }))
    }).collect()
}

#[cfg(test)]
#[path = "code_times_tests.rs"]
mod tests;
