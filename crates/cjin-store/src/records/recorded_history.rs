use crate::{DamagedRecord, Observation, RecordTime, Recorded, UNREADABLE_INPUTS};

pub fn recorded_history(
    unread: Vec<DamagedRecord>,
    readable: Vec<Observation>,
    inputs_lost: bool,
) -> Vec<Recorded> {
    let mut records: Vec<_> = unread.into_iter().map(Recorded::Damaged).collect();
    records.extend(readable.into_iter().map(|record| if inputs_lost {
        Recorded::Damaged(DamagedRecord { time: record.time, id: record.id, reason: UNREADABLE_INPUTS.into() })
    } else {
        Recorded::Read(record)
    }));
    records.sort_by(|a, b| place(a).cmp(&place(b)));
    records
}

fn place(record: &Recorded) -> (RecordTime, bool, &str) {
    match record {
        Recorded::Read(read) => (read.time, false, &read.id),
        Recorded::Damaged(damaged) => (damaged.time, true, &damaged.id),
    }
}

#[cfg(test)]
#[path = "recorded_history_tests.rs"]
mod tests;
