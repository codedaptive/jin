use crate::{parse_not_yet::parse_not_yet, parse_status::parse_status, status_gap::StatusGap, status_keys::status_keys, status_work::StatusWork};
use cjin_ting::NotReady;
use serde_json::Value;

pub(crate) fn status_in_flight(success: bool, stdout: &str) -> StatusWork {
    if !matches!(parse_not_yet(stdout), Ok(None)) || !success {
        return StatusWork::Busy;
    }
    let Ok(status @ Value::Object(_)) = serde_json::from_str(stdout) else {
        return StatusWork::Busy;
    };
    match status_keys(&status) {
        Some(NotReady::Failed(_)) => return StatusWork::Failed,
        Some(NotReady::NotYet(_)) => return StatusWork::Busy,
        Some(_) => return StatusWork::Idle,
        None => {}
    }
    match parse_status(Some(0), stdout, "") {
        (_, StatusGap::Late | StatusGap::Unread) => StatusWork::Busy,
        (Err(NotReady::Failed(_)), _) => StatusWork::Failed,
        (Err(NotReady::NotYet(_) | NotReady::PlainText(_)), _) => StatusWork::Busy,
        _ => StatusWork::Idle,
    }
}
