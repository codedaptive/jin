//! refusal_answer: what a verb answers for its problems and the files it could not read.
use super::SeamError;
use crate::report::Problem;

/// The error for `problems` and `unreadable` (files the verb could not read or check), or None when both are empty. Spec s9
/// takes the first exit that applies, and a problem (2) comes before could not finish (5): an unreadable file is
/// could not finish (`SeamError::Unreadable`) only when nothing else is wrong; otherwise every one is a problem,
/// `problems` then `unreadable`, in the order given.
pub(crate) fn refusal_answer(problems: Vec<Problem>, unreadable: Vec<Problem>) -> Option<SeamError> {
    match (problems.is_empty(), unreadable.is_empty()) {
        (true, true) => None,
        (true, false) => Some(SeamError::Unreadable(unreadable)),
        (false, _) => Some(SeamError::Problems(problems.into_iter().chain(unreadable).collect())),
    }
}
