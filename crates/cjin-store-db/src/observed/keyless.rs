use super::newest_time::newest_time;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Text}};
use cjin_store::{made_missing, RecordTime, UNREADABLE_KEY};
use super::record_id::record_id;
use std::collections::HashMap;

pub(super) type Groups<'a> = HashMap<&'a str, (Vec<&'a StorageRow>, Vec<(RecordTime, &'a str)>)>;

pub(crate) fn keyless<'a>(
    rows: &'a [StorageRow], times: &HashMap<String, Option<RecordTime>>,
) -> (Groups<'a>, Vec<(String, String)>) {
    let mut groups = Groups::new();
    let mut unknown = Vec::new();
    for row in rows {
        if matches!(row.get("forgotten"), Some(Int(n)) if *n != 0) {
            continue;
        }
        if let Some(Text(key)) = row.get("key") {
            groups.entry(key).or_default().0.push(row);
        } else {
            unknown.push((newest_time(row), record_id(row)));
        }
    }
    unknown.sort_unstable();
    if groups.is_empty() && !unknown.is_empty() {
        groups.insert("", (Vec::new(), unknown));
        return (groups, Vec::new());
    }
    let mut below = unknown.len();
    for (&key, (_, lost)) in &mut groups {
        let newest = times.get(key).copied().flatten();
        let start = unknown.partition_point(|&(time, _)| !made_missing(newest, Some(time)));
        below = below.min(start);
        lost.extend_from_slice(&unknown[start..]);
    }
    let unread = unknown[..below].iter().map(|&(_, id)| (id.into(), UNREADABLE_KEY.into())).collect();
    (groups, unread)
}

#[cfg(test)]
#[path = "keyless_tests.rs"]
mod tests;
