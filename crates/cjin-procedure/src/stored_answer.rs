use crate::answer_of;
use crate::stored_result::StoredResult;
use cjin_store::{counted, Counted, Observation, RecordTime};
use std::collections::HashMap;

pub(crate) fn stored_answer<'a>(test: &str, seen: impl IntoIterator<Item = &'a Observation>,
    cut: Option<RecordTime>,
    output: impl Fn(&str) -> Result<Option<String>, String>) -> Result<StoredResult, String> {
    let live: Vec<_> = seen.into_iter().filter(|row| Some(row.time) > cut).collect();
    let mut outputs: HashMap<_, _> = live.iter().map(|row| (row.id.as_str(), output(&row.id))).collect();
    let answer = match counted(test, live.iter().copied(), |id| outputs[id].clone())? {
        Counted::Kept { kept, .. } => answer_of(&kept),
        Counted::Missing(_) => return Ok(StoredResult::Missing),
        Counted::Skipped(_) => None,
    };
    let Some(mut answer) = answer else {
        return Ok(if cut.is_some() { StoredResult::Missing } else { StoredResult::Nothing });
    };
    if answer.outcome != "pass" {
        let Some(Ok(Some(message))) = outputs.remove(answer.result_id.as_str()) else {
            return Ok(StoredResult::Missing);
        };
        answer.message = message;
    }
    Ok(StoredResult::Answer(answer))
}

#[cfg(test)]
#[path = "stored_answer_tests.rs"]
mod tests;
