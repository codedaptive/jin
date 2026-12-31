use cjin_ting::{NotReady, NotYetWhy, TingError};

pub(crate) fn no_answer(error: &TingError) -> bool {
    matches!(error, TingError::NotYet { why: NotYetWhy::Silent(_), .. } | TingError::NotReady(NotReady::NotAsked))
}
