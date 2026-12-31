use cjin_report::Answer;
use cjin_store::{Observation, SKIPPED};

pub fn answer_of(observations: &[&Observation]) -> Option<Answer> {
    let results = observations.iter().copied().filter(|o| o.outcome != SKIPPED);
    let has = |outcome: &str| results.clone().any(|o| o.outcome == outcome);
    let outcome = match (has("pass"), has("fail"), has("error")) {
        (true, true, _) | (true, _, true) => "disputed",
        (_, true, _) => "fail",
        (_, _, true) => "error",
        _ => "pass",
    };
    let result = results.rev().find(|o| o.outcome == outcome || (outcome == "disputed" && o.outcome != "pass"))?;
    Some(Answer {
        outcome: outcome.to_string(),
        result_id: result.id.clone(),
        message: String::new(),
        reason: result.reason.clone(),
    })
}

#[cfg(test)]
#[path = "answer_of_tests.rs"]
mod tests;
