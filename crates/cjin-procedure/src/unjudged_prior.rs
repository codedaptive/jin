use crate::stored_answer::stored_answer;
use crate::stored_result::StoredResult;
use cjin_store::Observation;
use std::collections::HashMap;

pub(crate) fn unjudged_prior(test: &str, latest: Option<&str>, unusable: bool, observations: &HashMap<(String, String), Vec<Observation>>,
    output: impl Fn(&str) -> Result<Option<String>, String>) -> Result<Option<String>, String> {
    if unusable { return Ok(Some("not known".into())); }
    let Some(key) = latest else { return Ok(None) };
    let seen = observations.get(&(test.to_owned(), key.to_owned())).into_iter().flatten();
    Ok(match stored_answer(seen, output)? {
        StoredResult::Answer(answer) => Some(answer.outcome),
        StoredResult::Nothing | StoredResult::Missing(_) => None,
    })
}

#[cfg(test)]
#[path = "unjudged_prior_tests.rs"]
mod tests;
