use crate::{catch_up_error::CatchUpError, said_on_bound::said_on_bound};
use cjin_ting::TingError;

pub(crate) fn said_on_catch_up(error: CatchUpError, said: Option<String>) -> CatchUpError {
    match error {
        CatchUpError::Unchanged(TingError::NotReady(state)) => {
            CatchUpError::Unchanged(TingError::NotReady(said_on_bound(state, said)))
        }
        other => other,
    }
}
