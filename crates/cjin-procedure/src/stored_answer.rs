use crate::answer_of;
use cjin_rows::skip;
use cjin_report::Answer;
use cjin_store::Observation;

pub(crate) fn stored_answer<'a>(seen: impl IntoIterator<Item = &'a Observation>,
    output: impl Fn(&str) -> Result<Option<String>, String>) -> Result<Option<Answer>, String> {
    let mut results = Vec::new();
    for observation in seen {
        if skip(&observation.outcome, || output(&observation.id))? {
            continue;
        }
        results.push(observation);
    }
    let Some(mut answer) = answer_of(&results) else { return Ok(None) };
    if answer.outcome != "pass" {
        answer.message = output(&answer.result_id)?.unwrap_or_default();
    }
    Ok(Some(answer))
}

#[cfg(test)]
#[path = "stored_answer_tests.rs"]
mod tests;
