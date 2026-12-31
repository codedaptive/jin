use crate::{RecordTime, StoredResult};
use std::collections::BTreeMap;

pub(crate) fn code_times<'a>(
    codes: &'a [(String, RecordTime)],
    groups: &BTreeMap<&String, Vec<(&StoredResult, bool)>>,
    unknown: &[&StoredResult],
) -> BTreeMap<&'a String, RecordTime> {
    codes.iter().filter_map(|(key, registered)| {
        let rows = groups.get(key).map(Vec::as_slice).unwrap_or_default();
        let newest_unknown = unknown.iter().filter(|r| r.key == *key).map(|r| r.time).max();
        if rows.is_empty() && newest_unknown.is_none() {
            return Some((key, *registered));
        }
        if !rows.iter().any(|(r, older)| !older && !r.forgotten) {
            return None;
        }
        let newest = rows.iter().map(|(r, _)| r.time).max().max(newest_unknown);
        let standing = rows.iter().filter(|(r, _)| !r.forgotten).map(|(r, _)| r.time).max()?;
        Some((key, if newest == Some(standing) { *registered } else { standing }))
    }).collect()
}

#[cfg(test)]
#[path = "code_times_tests.rs"]
mod tests;
