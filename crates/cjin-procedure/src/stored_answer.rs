use crate::answer_of;
use crate::stored_result::StoredResult;
use cjin_store::{counted, Counted, Observation};
use std::fmt;

struct UnreadOutput {
    id: String,
    error: String,
}

impl fmt::Display for UnreadOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.error)
    }
}

pub(crate) fn stored_answer<'a>(seen: impl IntoIterator<Item = &'a Observation>,
    output: impl Fn(&str) -> Result<Option<String>, String>) -> Result<StoredResult, String> {
    let results = match counted(seen, |id| output(id).map_err(|error| UnreadOutput { id: id.into(), error })) {
        Ok(Counted::Kept(results)) => results,
        Ok(Counted::Missing(id)) | Err(UnreadOutput { id, .. }) => return Ok(StoredResult::Missing(id)),
    };
    let Some(mut answer) = answer_of(&results) else { return Ok(StoredResult::Nothing) };
    if answer.outcome != "pass" {
        answer.message = match output(&answer.result_id) {
            Ok(message) => message.unwrap_or_default(),
            Err(_) => return Ok(StoredResult::Missing(answer.result_id)),
        };
    }
    Ok(StoredResult::Answer(answer))
}

#[cfg(test)]
#[path = "stored_answer_tests.rs"]
mod tests;
