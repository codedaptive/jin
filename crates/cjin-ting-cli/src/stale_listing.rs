use crate::{catch_up_error::CatchUpError, CliTing};
use cjin_ting::{NotReady, TingError};

impl CliTing {
    pub(crate) fn stale_listing(&self, error: CatchUpError) -> TingError {
        match error {
            CatchUpError::Behind(text) if !cjin_runner::stop_requested() => TingError::NotReady(NotReady::Stale(text)),
            error => error.into(),
        }
    }
}
