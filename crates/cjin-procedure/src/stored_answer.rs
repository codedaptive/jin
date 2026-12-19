use crate::answer_of;
use cjin_rows::skip;
use cjin_report::Answer;
use cjin_store::Observation;

pub(crate) fn stored_answer<'a>(seen: impl IntoIterator<Item = &'a Observation>,
    output: impl Fn(&str) -> Result<Option<String>, String>) -> Result<Option<Answer>, String> {
    let mut results = Vec::new();
    let mut errors = std::collections::BTreeMap::new();
    for observation in seen {
        if observation.outcome == "error" {
            let text = output(&observation.id)?.unwrap_or_default();
            if skip("error", &text) {
                continue;
            }
            errors.insert(&observation.id, text);
        }
        results.push(observation);
    }
    let Some(mut answer) = answer_of(&results) else { return Ok(None) };
    if answer.outcome != "pass" {
        answer.message = match errors.remove(&answer.result_id) {
            Some(text) => text,
            None => output(&answer.result_id)?.unwrap_or_default(),
        };
    }
    Ok(Some(answer))
}

#[cfg(test)]
#[path = "stored_answer_tests.rs"]
mod tests;
