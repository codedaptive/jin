use crate::{catch_up_by::CatchUpBy, old_version::old_version, parse_not_yet::parse_not_yet, parse_status::parse_status, status_gap::StatusGap, status_keys::status_keys, status_work::StatusWork};
use cjin_ting::NotReady;
use serde_json::Value;

pub(crate) fn status_in_flight(success: bool, stdout: &str) -> StatusWork {
    if old_version(stdout).is_some() {
        return StatusWork::Idle;
    }
    match parse_not_yet(stdout) {
        Ok(Some((why, StatusGap::Read))) => return StatusWork::Busy(why),
        Ok(None) if success => {}
        _ => return StatusWork::Unread,
    }
    let Ok(status @ Value::Object(_)) = serde_json::from_str(stdout) else {
        return StatusWork::Unread;
    };
    let reading = status_keys(&status, stdout)
        .map_or_else(|| parse_status(Some(0), stdout, ""), |(error, gap)| (Err(error), gap));
    match reading {
        (_, StatusGap::UnknownState) => StatusWork::Unread,
        (Err(NotReady::NotYet(why)), _) => StatusWork::Busy(why),
        (Err(NotReady::Stale(why)), _) => StatusWork::Stale(if why == crate::parse_status::REINDEX_RECOMMENDED {
            CatchUpBy::Index
        } else {
            CatchUpBy::Sync
        }),
        (_, StatusGap::Late | StatusGap::Unread) | (Err(NotReady::PlainText(_)), _) => StatusWork::Unread,
        (Err(NotReady::Failed(_)), _) => StatusWork::Failed,
        _ => StatusWork::Idle,
    }
}
