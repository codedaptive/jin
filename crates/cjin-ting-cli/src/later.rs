use crate::{effective_bound::effective_bound, round_up_secs::round_up_secs, CliTing};
use cjin_ting::{NotReady, TingError};
use std::time::{Duration, Instant};

pub const QUESTION_BOUND: Duration = Duration::from_secs(60);

impl CliTing {
    pub(crate) fn later<T>(
        &self,
        end: Option<Instant>,
        ask: impl FnOnce(Option<Instant>) -> Result<T, TingError>,
    ) -> Result<T, TingError> {
        let now = Instant::now();
        let until = effective_bound(end, now, self.question_bound);
        ask(Some(until)).map_err(|error| match error {
            TingError::Other(ref message) if cjin_runner::ended_by_stop(message) => error,
            TingError::NothingIndexedUnder(_) => error,
            _ => TingError::NotReady(NotReady::from_error(
                error,
                Duration::from_secs(round_up_secs(until.saturating_duration_since(now))),
            )),
        })
    }
}
