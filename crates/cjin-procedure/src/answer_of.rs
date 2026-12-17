//! What a test's observations say together.
use cjin_report::Answer;
use cjin_store::Observation;

/// The answer of `observations` taken together, or None when there are none: a pass beside a failure or an error is
/// `disputed`; otherwise `fail`, `error` or `pass`. The result id is that of the newest observation of the outcome
/// (for a dispute, the newest that did not pass).
pub fn answer_of(observations: &[&Observation]) -> Option<Answer> {
    let last = observations.last()?;
    let has = |o: &str| observations.iter().any(|x| x.outcome == o);
    let outcome = match (has("pass"), has("fail"), has("error")) {
        (true, true, _) | (true, _, true) => "disputed",
        (_, true, _) => "fail",
        (_, _, true) => "error",
        _ => "pass",
    };
    let result = observations.iter().rev().find(|o| o.outcome == outcome || (outcome == "disputed" && o.outcome != "pass"));
    let result_id = result.copied().unwrap_or(last).id.clone();
    Some(Answer { outcome: outcome.to_string(), result_id, message: String::new() })
}
