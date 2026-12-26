use crate::{checkpoint::checkpoint, round_up_secs::round_up_secs, CliTing};
use cjin_ting::{all_left_out, NotReady, TingError};
use std::collections::BTreeSet;
use std::time::Instant;

impl CliTing {
    pub(crate) fn stale_left_out(&self, count: u64, until: Instant, left_out: &BTreeSet<String>) -> Result<bool, TingError> {
        let lasts = round_up_secs(until.saturating_duration_since(Instant::now()));
        match checkpoint(self, Some(until), lasts) {
            Err(stop @ (TingError::Stopped(..) | TingError::NotReady(NotReady::Stopped(..)))) => Err(stop),
            Ok(Some((_, Some(names)))) => Ok(all_left_out(&names, count, left_out)),
            _ => Ok(false),
        }
    }
}
