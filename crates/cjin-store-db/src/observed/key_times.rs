use super::newest_time::newest_time;
use ccsrv_db::persistence_kit::{StorageRow, TypedValue::{Int, Text}};
use cjin_store::{standing_time, RecordTime};
use std::collections::HashMap;

pub(crate) fn key_times(observations: &[StorageRow]) -> HashMap<String, Option<RecordTime>> {
    let mut grouped: HashMap<_, Vec<_>> = HashMap::new();
    for row in observations {
        let Some(Text(key)) = row.get("key") else { continue };
        let forgotten = matches!(row.get("forgotten"), Some(Int(n)) if *n != 0);
        grouped.entry(key.clone()).or_default().push((newest_time(row), forgotten));
    }
    grouped.into_iter().map(|(key, records)| (key, standing_time(records))).collect()
}

#[cfg(test)]
#[path = "key_times_tests.rs"]
mod tests;
