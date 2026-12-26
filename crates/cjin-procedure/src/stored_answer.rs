use crate::answer_of;
use crate::stored_result::StoredResult;
use cjin_store::{counted, Counted, Observation, RecordTime};
use std::collections::HashMap;

pub(crate) fn stored_answer<'a>(seen: impl IntoIterator<Item = &'a Observation>,
    cut: Option<RecordTime>,
    output: impl Fn(&str) -> Result<Option<String>, String>) -> Result<StoredResult, String> {
    let live: Vec<_> = seen.into_iter().filter(|row| Some(row.time) > cut).collect();
    let mut outputs: HashMap<_, _> = live.iter().map(|row| (row.id.as_str(), output(&row.id))).collect();
    let answer = match counted(live.iter().copied(), |id| outputs[id].clone())? {
        Counted::Kept { kept, unread } => {
            let damaged = live.iter().filter(|row| unread.iter().any(|(id, _)| *id == row.id)).map(|row| row.time).max();
            if damaged.is_some() && kept.last().map(|row| row.time) <= damaged {
                return Ok(StoredResult::Missing);
            }
            answer_of(&kept)
        }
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
