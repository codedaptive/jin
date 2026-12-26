use crate::{DamagedRecord, Recorded};

pub fn damaged_records(records: &[Recorded]) -> Vec<&DamagedRecord> {
    records.iter().rev().filter_map(|record| match record {
        Recorded::Damaged(damaged) => Some(damaged),
        Recorded::Read(_) => None,
    }).collect()
}

#[cfg(test)]
#[path = "damaged_records_tests.rs"]
mod tests;
