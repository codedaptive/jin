use crate::answer_of;
use crate::stored_result::StoredResult;
use cjin_store::{counted, Counted, Observation, RecordTime, Unusable};
use std::collections::HashMap;

pub(crate) fn stored_answer<'a>(seen: impl IntoIterator<Item = &'a Observation>,
    cut: Option<RecordTime>,
    output: impl Fn(&str) -> Result<Option<String>, String>) -> Result<StoredResult, String> {
    let (mut live, mut outputs, mut damaged) = (Vec::new(), HashMap::new(), None);
    for row in seen.into_iter().filter(|row| Some(row.time) > cut) {
        match output(&row.id) {
            Ok(None) => continue,
            Err(e) if Unusable::of(&e).is_some() => return Err(e),
            Err(_) => damaged = damaged.max(Some(row.time)),
            Ok(Some(text)) => {
                outputs.insert(row.id.as_str(), text);
                live.push(row);
            }
        }
    }
    let Counted::Kept { kept, .. } = counted(live, |id| Ok::<_, String>(outputs.get(id).cloned()))? else {
        return Ok(StoredResult::Missing);
    };
    if damaged.is_some() && kept.last().map(|row| row.time) <= damaged {
        return Ok(StoredResult::Missing);
    }
    let Some(mut answer) = answer_of(&kept) else {
        return Ok(if cut.is_some() { StoredResult::Missing } else { StoredResult::Nothing });
    };
    if answer.outcome != "pass" {
        let Some(message) = outputs.remove(answer.result_id.as_str()) else {
            return Ok(StoredResult::Missing);
        };
        answer.message = message;
    }
    Ok(StoredResult::Answer(answer))
}

#[cfg(test)]
#[path = "stored_answer_tests.rs"]
mod tests;
