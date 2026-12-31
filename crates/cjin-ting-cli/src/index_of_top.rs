use crate::{is_top::is_top, status_gap::StatusGap, unknown_form::unknown_form};
use cjin_ting::NotReady;
use serde_json::Value;
use std::path::Path;

pub(crate) fn index_of_top(status: &Value, top: &Path, stdout: &str) -> Result<(), (NotReady, StatusGap)> {
    match &status["projectPath"] {
        Value::Null => Ok(()),
        Value::String(folder) if is_top(folder, top) => Ok(()),
        Value::String(_) => Err((NotReady::NoIndex, StatusGap::Read)),
        _ => Err((unknown_form(stdout), StatusGap::Unread)),
    }
}
