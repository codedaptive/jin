use super::time_of::time_of;
use ccsrv_db::persistence_kit::StorageRow;
use cjin_store::RecordTime;

pub(crate) fn unreadable_time(time: Option<RecordTime>, registration: &StorageRow) -> bool {
    time == Some(RecordTime::Unreadable) || time_of(registration).is_none()
}

#[cfg(test)]
#[path = "unreadable_time_tests.rs"]
mod tests;
