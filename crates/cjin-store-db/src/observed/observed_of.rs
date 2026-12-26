use super::{decode::decode, sets::Sets};
use super::newest_time::newest_time;
use super::record_id::record_id;
use ccsrv_db::persistence_kit::StorageRow;
use cjin_store::{observed_history, Observed, RecordTime, UNREADABLE_KEY};
use super::key_times::key_times;
use super::keyless::keyless;
use std::collections::{BTreeSet, HashMap};

pub(super) fn observed_of(
    test: &str,
    rows: &[StorageRow],
    sets: Option<&Sets>,
    lost: &BTreeSet<String>,
) -> HashMap<(String, String), Observed> {
    keyless(rows, &key_times(rows)).0.into_iter().map(|(key, (group, unknown))| {
        ((test.into(), key.into()), history(group, sets, unknown, lost.contains(key)))
    }).collect()
}

fn history<'a>(
    rows: Vec<&'a StorageRow>,
    sets: Option<&Sets>,
    unknown: impl IntoIterator<Item = (RecordTime, &'a str)>,
    inputs_lost: bool,
) -> Observed {
    let mut records = Vec::with_capacity(rows.len());
    let mut missing = Vec::new();
    for row in rows {
        match decode(row, sets) {
            Ok(record) => records.push(record),
            Err(reason) => missing.push((newest_time(row), record_id(row).into(), reason)),
        }
    }
    missing.extend(unknown.into_iter().map(|(time, id)| (time, id.into(), UNREADABLE_KEY.into())));
    observed_history(missing, records, inputs_lost)
}

#[cfg(test)]
#[path = "observed_of_tests.rs"]
mod tests;
