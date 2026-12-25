use cjin_ting::{NotYetWhy, TingError, NOT_ASKED_PAST_DEADLINE};

pub(crate) fn no_answer(error: &TingError) -> bool {
    match error {
        TingError::NotYet { why: NotYetWhy::Silent(_), .. } => true,
        TingError::Other(message) => message == NOT_ASKED_PAST_DEADLINE,
        _ => false,
    }
}
