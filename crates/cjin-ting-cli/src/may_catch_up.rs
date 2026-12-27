use crate::{catch_up_error::CatchUpError, CliTing};
use cjin_ting::{NotReady, TingError};
use std::time::Instant;

impl CliTing {
    pub(crate) fn may_catch_up(&self, end: Instant) -> Result<Option<NotReady>, CatchUpError> {
        let (answer, gap, _, _) = self.status_read(Some(end));
        match answer {
            Ok(()) | Err(NotReady::Silent(_)) => Ok(None),
            Err(state @ NotReady::Stale(_)) => Ok(Some(state)),
            Err(NotReady::NoIndex) => Err(CatchUpError::Unchanged(TingError::NoIndex(self.top.clone()))),
            Err(stop @ NotReady::Stopped(..)) => Err(CatchUpError::Unchanged(TingError::from(stop))),
            Err(state) if self.asks_again(&state, gap, end) => Ok(Some(state)),
            Err(state) => Err(CatchUpError::Unchanged(TingError::from(state))),
        }
    }
}
