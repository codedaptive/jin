use crate::{status_gap::StatusGap, unknown_form::unknown_form};
use cjin_ting::NotReady;
use serde_json::Value;

pub(crate) fn worktree_mismatch(status: &Value, stdout: &str) -> Option<(NotReady, StatusGap)> {
    match status.get("worktreeMismatch")? {
        Value::Null | Value::Bool(false) => None,
        Value::Object(_) => Some((NotReady::NoIndex, StatusGap::Read)),
        _ => Some((unknown_form(stdout), StatusGap::Unread)),
    }
}
