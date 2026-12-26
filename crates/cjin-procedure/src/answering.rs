use cjin_store::{damaged_records, Observation, RecordTime, Recorded};

pub(crate) fn answering(records: &[Recorded]) -> (Option<RecordTime>, Vec<&Observation>) {
    let cut = damaged_records(records).first().map(|damaged| damaged.time);
    let reads = records.iter().filter_map(|record| match record {
        Recorded::Read(read) if Some(read.time) > cut => Some(read),
        _ => None,
    }).collect();
    (cut, reads)
}

#[cfg(test)]
#[path = "answering_tests.rs"]
mod tests;
