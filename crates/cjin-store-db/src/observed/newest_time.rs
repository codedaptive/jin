use super::time_of::time_of;
use ccsrv_db::persistence_kit::StorageRow;
use cjin_store::RecordTime;

pub(crate) fn newest_time(row: &StorageRow) -> RecordTime {
    time_of(row).map_or(RecordTime::Unreadable, RecordTime::At)
}

#[cfg(test)]
#[path = "newest_time_tests.rs"]
mod tests;
