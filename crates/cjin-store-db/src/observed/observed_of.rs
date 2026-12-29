use super::{decode::decode, output_text, sets::Sets};
use super::newest_time::newest_time;
use super::record_id::record_id;
use crate::support::output_of::output_of;
use ccsrv_db::persistence_kit::StorageRow;
use cjin_store::{read_outcome, recorded_history, test_kind, DamagedRecord, RecordTime, Recorded, RunnerKinds, UNREADABLE_KEY};
use super::key_times::key_times;
use super::keyless::keyless;
use std::collections::{BTreeSet, HashMap};

pub(super) fn observed_of(
    test: &str,
    rows: &[StorageRow],
    sets: Option<&Sets>,
    outputs: &HashMap<i64, StorageRow>,
    lost: &BTreeSet<String>,
    kinds: &RunnerKinds,
) -> HashMap<(String, String), Vec<Recorded>> {
    let kind = test_kind(kinds, test);
    let outcome = |outcome, text: &str| read_outcome(kind, outcome, test, text);
    keyless(rows, &key_times(rows)).0.into_iter().map(|(key, (group, unknown))| {
        ((test.into(), key.into()), history(group, sets, outputs, unknown, lost.contains(key), outcome))
    }).collect()
}

fn history<'a>(
    rows: Vec<&'a StorageRow>,
    sets: Option<&Sets>,
    outputs: &HashMap<i64, StorageRow>,
    unknown: impl IntoIterator<Item = (RecordTime, &'a str)>,
    inputs_lost: bool,
    outcome: impl Fn(String, &str) -> String,
) -> Vec<Recorded> {
    let mut records = Vec::with_capacity(rows.len());
    let mut damaged = Vec::new();
    for row in rows {
        let output = output_of(row, outputs);
        match decode(row, sets, output) {
            Ok(mut record) => {
                if let Ok(text) = output_text(output) {
                    record.outcome = outcome(record.outcome, text);
                }
                records.push(record);
            }
            Err(reason) => damaged.push(DamagedRecord { time: newest_time(row), id: record_id(row).into(), reason }),
        }
    }
    damaged.extend(unknown.into_iter().map(|(time, id)| DamagedRecord { time, id: id.into(), reason: UNREADABLE_KEY.into() }));
    recorded_history(damaged, records, inputs_lost)
}

#[cfg(test)]
#[path = "observed_of_tests.rs"]
mod tests;
