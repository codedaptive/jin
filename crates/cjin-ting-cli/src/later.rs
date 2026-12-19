use crate::CliTing;
use cjin_ting::{NotReady, TingError};
use std::time::{Duration, Instant};

pub const QUESTION_BOUND: Duration = Duration::from_secs(60);

impl CliTing {
    pub(crate) fn later<T>(&self, ask: impl FnOnce(Option<Instant>) -> Result<T, TingError>) -> Result<T, TingError> {
        ask(Some(Instant::now() + self.question_bound)).map_err(|error| match error {
            TingError::Other(_) if self.past_deadline() || cjin_runner::stop_requested() => error,
            _ => TingError::NotReady(NotReady::from_error(error, self.question_bound)),
        })
    }
}
