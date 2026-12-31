use crate::{catch_up_error::CatchUpError, no_answer::no_answer, no_answer_state::no_answer_state};
use cjin_ting::TingError;

pub(crate) fn kept_on_no_answer(kept: Option<CatchUpError>, error: CatchUpError) -> CatchUpError {
    match kept.filter(|kept| !is_no_answer(kept)) {
        Some(kept) if is_no_answer(&error) => kept,
        _ => error,
    }
}

fn is_no_answer(error: &CatchUpError) -> bool {
    match error {
        CatchUpError::NotAsked => true,
        CatchUpError::Unchanged(TingError::NotReady(state)) => no_answer_state(state),
        CatchUpError::Unchanged(error) => no_answer(error),
        CatchUpError::Behind(_) => false,
    }
}
