use super::{Key, State};
use cjin_store::{standing_time, RecordTime};

pub(super) fn key_time(state: &State, id: &Key) -> Option<RecordTime> {
    standing_time(
        state.runs.get(id).into_iter().flatten().map(|run| (RecordTime::At(run.4), run.1)),
    )
}

#[cfg(test)]
#[path = "key_time_tests.rs"]
mod tests;
