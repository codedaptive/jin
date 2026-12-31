use crate::{part::part, reasons::reasons, status_gap::StatusGap};
use cjin_ting::NotReady;
use serde_json::Value;

pub(crate) fn index_state(
    status: &Value, unknown: impl FnOnce(StatusGap) -> NotReady,
) -> Result<(), (NotReady, Vec<String>)> {
    let state = &status["index"]["state"];
    let answer = match state.as_str() {
        Some("partial") => NotReady::Incomplete(reasons(status).unwrap_or_else(|| "index state partial".into())),
        Some("failed") => NotReady::Failed(reasons(status).unwrap_or_else(|| "index state failed".into())),
        Some("complete") => return Ok(()),
        Some(_) => unknown(StatusGap::UnknownState),
        None if state.is_null() => return Ok(()),
        None => return Err((unknown(StatusGap::Unread), vec![])),
    };
    Err((answer, vec![part("index.state", state)]))
}
