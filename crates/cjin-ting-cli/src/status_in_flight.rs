use crate::{parse_not_yet::parse_not_yet, parse_status::parse_status, status_gap::StatusGap, status_keys::status_keys};
use cjin_ting::NotReady;
use serde_json::Value;

pub(crate) fn status_in_flight(success: bool, stdout: &str) -> bool {
    if !matches!(parse_not_yet(stdout), Ok(None)) || !success {
        return true;
    }
    let Ok(status @ Value::Object(_)) = serde_json::from_str(stdout) else {
        return true;
    };
    if let Some(answer) = status_keys(&status) {
        return matches!(answer, NotReady::NotYet(_));
    }
    let (answer, gap) = parse_status(Some(0), stdout, "");
    matches!(gap, StatusGap::Late | StatusGap::Unread)
        || matches!(answer, Err(NotReady::NotYet(_) | NotReady::PlainText(_)))
}
