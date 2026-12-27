use crate::{catch_up_by::CatchUpBy, old_version::old_version, parse_not_yet::parse_not_yet, parse_status::parse_status, reindex::REINDEX_RECOMMENDED, status_gap::StatusGap, status_work::StatusWork};
use cjin_ting::NotReady;
use std::path::Path;

pub(crate) fn status_in_flight(success: bool, stdout: &str, top: &Path) -> StatusWork {
    if old_version(stdout).is_some() {
        return StatusWork::Idle;
    }
    match parse_not_yet(stdout, top, "status") {
        Ok(Some((why, StatusGap::Read))) => return StatusWork::Busy(why),
        Ok(None) if success => {}
        Err(NotReady::NoIndex) => return StatusWork::Failed,
        _ => return StatusWork::Unread,
    }
    let (answer, gap, _, _) = parse_status(Some(0), stdout, "", top);
    match (answer, gap) {
        (_, StatusGap::UnknownState | StatusGap::Late) | (Err(NotReady::PlainText(_)), _) => StatusWork::Unread,
        (Err(NotReady::NotYet(why)), _) => StatusWork::Busy(why),
        (Err(NotReady::Stale(why)), _) => StatusWork::Stale(if why == REINDEX_RECOMMENDED {
            CatchUpBy::Index
        } else {
            CatchUpBy::Sync
        }, why),
        (Err(NotReady::Failed(_)), StatusGap::Settled) => StatusWork::Idle,
        (_, StatusGap::Unread) | (Err(NotReady::Failed(_) | NotReady::NoIndex), _) => StatusWork::Failed,
        _ => StatusWork::Idle,
    }
}
