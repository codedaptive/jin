use cjin_store::{damaged_records, Observation, Recorded};

pub(super) fn newest_reads(history: &[Recorded], readable: Vec<Observation>) -> Option<Vec<Observation>> {
    let cut = damaged_records(history).first().map(|damaged| damaged.time);
    let kept: Vec<_> = readable.into_iter().filter(|row| Some(row.time) > cut).collect();
    (cut.is_none() || !kept.is_empty()).then_some(kept)
}
