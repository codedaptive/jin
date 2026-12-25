use crate::catch_up_error::CatchUpError;
use cjin_ting::{NotReady, TingError};

pub(crate) trait CutAnswer {
    fn cut() -> Self;
}

impl CutAnswer for NotReady {
    fn cut() -> Self {
        NotReady::StoppedAtBound
    }
}

impl CutAnswer for TingError {
    fn cut() -> Self {
        TingError::NotReady(NotReady::cut())
    }
}

impl CutAnswer for CatchUpError {
    fn cut() -> Self {
        CatchUpError::Unchanged(TingError::cut())
    }
}
