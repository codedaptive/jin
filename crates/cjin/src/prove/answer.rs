//! A test's outcome from its observations.

use crate::store::Observation;

/// What the observations of a test's matching registrations say: `pass`, `fail`, `error` or `disputed`, and the
/// newest observation's id (the result id).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub outcome: String,
    pub result_id: String,
}

/// The answer from `observations` (all matching registrations together): a pass and a fail or error among them
/// is a dispute; otherwise a fail or error wins over a pass; None when there is none.
pub fn answer_of(observations: &[&Observation]) -> Option<Answer> {
    let last = observations.last()?;
    let has = |o: &str| observations.iter().any(|x| x.outcome == o);
    let outcome = match (has("pass"), has("fail"), has("error")) {
        (true, true, _) | (true, _, true) => "disputed",
        (_, true, _) => "fail",
        (_, _, true) => "error",
        _ => "pass",
    };
    Some(Answer { outcome: outcome.to_string(), result_id: last.id.clone() })
}
