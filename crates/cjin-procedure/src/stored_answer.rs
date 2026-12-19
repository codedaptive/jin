use crate::answer_of;
use crate::stored_result::StoredResult;
use cjin_store::{counted, Counted, Observation, Unusable};

pub(crate) fn stored_answer<'a>(seen: impl IntoIterator<Item = &'a Observation>,
    output: impl Fn(&str) -> Result<Option<String>, String>) -> Result<StoredResult, String> {
    let results = match counted(seen, &output)? {
        Counted::Kept(results, _) => results,
        Counted::Missing(id, _) => return Ok(StoredResult::Missing(id)),
    };
    let Some(mut answer) = answer_of(&results) else { return Ok(StoredResult::Nothing) };
    if answer.outcome != "pass" {
        answer.message = match output(&answer.result_id) {
            Ok(message) => message.unwrap_or_default(),
            Err(e) if Unusable::of(&e).is_some() => return Err(e),
            Err(_) => return Ok(StoredResult::Missing(answer.result_id)),
        };
    }
    Ok(StoredResult::Answer(answer))
}

#[cfg(test)]
#[path = "stored_answer_tests.rs"]
mod tests;
