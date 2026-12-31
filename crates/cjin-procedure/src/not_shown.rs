use crate::stored_result::StoredResult;

pub(crate) fn not_shown(
    holds: bool,
    newest: impl FnOnce() -> Result<StoredResult, String>,
) -> Result<Option<String>, String> {
    if holds {
        return Ok(None);
    }
    Ok(match newest()? {
        StoredResult::Answer(answer) if answer.outcome != "pass" => Some(answer.outcome),
        StoredResult::Missing(_) => Some("unreadable".into()),
        _ => None,
    })
}
