use crate::{catch_up_error::CatchUpError, CliTing};
use cjin_ting::{NotReady, TingError};
use std::time::Instant;

impl CliTing {
    pub(crate) fn may_catch_up(&self, end: Instant) -> Result<(), CatchUpError> {
        let (answer, gap, _) = self.status_read(Some(end));
        match answer {
            Ok(()) | Err(NotReady::Stale(_) | NotReady::Silent(_)) => Ok(()),
            Err(NotReady::NoIndex) => Err(CatchUpError::Unchanged(TingError::NoIndex(self.top.clone()))),
            Err(state) if self.asks_again(&state, gap, end) => Ok(()),
            Err(state) => Err(CatchUpError::Unchanged(TingError::NotReady(state))),
        }
    }
}
