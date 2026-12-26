use cjin_store::Observation;

pub(crate) fn time_ordered(mut records: Vec<&Observation>) -> Vec<&Observation> {
    records.sort_by_key(|record| record.time);
    records
}

#[cfg(test)]
#[path = "time_ordered_tests.rs"]
mod tests;
