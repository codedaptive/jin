use crate::stored_answer::stored_answer;
use crate::stored_result::StoredResult;
use cjin_store::Observation;
use std::collections::HashMap;

pub(crate) fn unjudged_prior(test: &str, latest: Option<&str>, observations: &HashMap<(String, String), Vec<Observation>>,
    output: impl Fn(&str) -> Result<Option<String>, String>) -> Result<Option<String>, String> {
    let result = match latest {
        Some(key) => stored_answer(observations.get(&(test.to_owned(), key.to_owned())).into_iter().flatten(), output)?,
        None => stored_answer(observations.iter().filter(|((id, _), _)| id == test).flat_map(|(_, seen)| seen), output)?,
    };
    Ok(match result {
        StoredResult::Answer(answer) => Some(answer.outcome),
        StoredResult::Nothing | StoredResult::Missing(_) => None,
    })
}

#[cfg(test)]
#[path = "unjudged_prior_tests.rs"]
mod tests;
