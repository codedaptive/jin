use crate::RecordTime;

pub fn standing_time(records: impl IntoIterator<Item = (RecordTime, bool)>) -> Option<RecordTime> {
    records.into_iter().filter_map(|(time, forgotten)| (!forgotten).then_some(time)).max()
}

#[cfg(test)]
#[path = "standing_time_tests.rs"]
mod tests;
