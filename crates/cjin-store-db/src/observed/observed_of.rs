use super::{decode::decode, sets::Sets};
use super::newest_time::newest_time;
use super::record_id::record_id;
use ccsrv_db::{int_of, persistence_kit::StorageRow};
use cjin_store::{recorded_history, DamagedRecord, RecordTime, Recorded, UNREADABLE_KEY};
use super::key_times::key_times;
use super::keyless::keyless;
use std::collections::{BTreeSet, HashMap};

pub(super) fn observed_of(
    test: &str,
    rows: &[StorageRow],
    sets: Option<&Sets>,
    outputs: &HashMap<i64, StorageRow>,
    lost: &BTreeSet<String>,
) -> HashMap<(String, String), Vec<Recorded>> {
    keyless(rows, &key_times(rows)).0.into_iter().map(|(key, (group, unknown))| {
        ((test.into(), key.into()), history(group, sets, outputs, unknown, lost.contains(key)))
    }).collect()
}

fn history<'a>(
    rows: Vec<&'a StorageRow>,
    sets: Option<&Sets>,
    outputs: &HashMap<i64, StorageRow>,
    unknown: impl IntoIterator<Item = (RecordTime, &'a str)>,
    inputs_lost: bool,
) -> Vec<Recorded> {
    let mut records = Vec::with_capacity(rows.len());
    let mut damaged = Vec::new();
    for row in rows {
        match decode(row, sets, outputs.get(&int_of(row, "serial"))) {
            Ok(record) => records.push(record),
            Err(reason) => damaged.push(DamagedRecord { time: newest_time(row), id: record_id(row).into(), reason }),
        }
    }
    damaged.extend(unknown.into_iter().map(|(time, id)| DamagedRecord { time, id: id.into(), reason: UNREADABLE_KEY.into() }));
    recorded_history(damaged, records, inputs_lost)
}

#[cfg(test)]
#[path = "observed_of_tests.rs"]
mod tests;
