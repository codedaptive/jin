use crate::catch_up_error::CatchUpError;
use cjin_ting::{NotReady, StopKind, TingError};

pub(crate) trait CutAnswer {
    fn cut() -> Self;
    fn told() -> Self;
}

impl CutAnswer for NotReady {
    fn cut() -> Self {
        NotReady::Stopped(StopKind::Bound, "the call's --within bound passed; the same command asks again".into(), None)
    }

    fn told() -> Self {
        NotReady::Stopped(StopKind::Told, "the wait for Ting was ended because Jin was told to stop; the same command asks again".into(), None)
    }
}

impl CutAnswer for TingError {
    fn cut() -> Self {
        TingError::from(NotReady::cut())
    }

    fn told() -> Self {
        TingError::from(NotReady::told())
    }
}

impl CutAnswer for CatchUpError {
    fn cut() -> Self {
        CatchUpError::Unchanged(TingError::cut())
    }

    fn told() -> Self {
        CatchUpError::Unchanged(TingError::told())
    }
}
