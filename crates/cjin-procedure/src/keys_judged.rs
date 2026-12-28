use crate::{observed_answer::observed_answer, stored_result::StoredResult};
use cjin_store::Recorded;
use std::collections::{BTreeMap, HashMap};

pub(crate) type Histories = HashMap<(String, String), Vec<Recorded>>;

pub(crate) fn keys_judged<'a>(
    test: &str,
    observations: &'a Histories,
    output: impl Fn(&str) -> Result<Option<String>, String>,
) -> Result<(BTreeMap<&'a str, StoredResult>, Histories), String> {
    let mut answers = BTreeMap::new();
    let mut unanswered = HashMap::new();
    for (pair, history) in observations.iter().filter(|((name, _), _)| name == test) {
        let answer = observed_answer(test, Some(history.as_slice()), &output)?;
        if !matches!(answer, StoredResult::Answer(_)) {
            unanswered.insert(pair.clone(), history.clone());
        }
        answers.insert(pair.1.as_str(), answer);
    }
    Ok((answers, unanswered))
}

#[cfg(test)]
#[path = "keys_judged_tests.rs"]
mod tests;
