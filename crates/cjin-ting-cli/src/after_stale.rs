use crate::{reindex::REINDEX_RECOMMENDED, round_up_secs::round_up_secs, CliTing};
use cjin_ting::{NotReady, TingError};
use std::collections::BTreeSet;
use std::process::Child;
use std::time::{Duration, Instant};

impl CliTing {
    pub(crate) fn after_stale(
        &self,
        why: String,
        until: Instant,
        count: u64,
        sync: &mut Option<(Child, cjin_runner::Family)>,
        left_out: &BTreeSet<String>,
    ) -> Result<Option<NotReady>, NotReady> {
        let end = self.within(until);
        let reindex = why == REINDEX_RECOMMENDED;
        let stale = NotReady::Stale(why);
        if Instant::now() < end && !reindex && !left_out.is_empty()
            && self.stale_left_out(count, until, left_out).map_err(|stop| NotReady::from_error(stop, Duration::ZERO))?
        {
            return Ok(None);
        }
        if Instant::now() >= end {
            return Err(self.cut_or(Some(until), stale));
        }
        let started = if reindex { self.ensure_index(sync) } else { self.ensure_sync(sync) };
        started.map_err(|error: TingError| {
            NotReady::from_error(error, Duration::from_secs(round_up_secs(
                self.ready_bound.min(end.saturating_duration_since(Instant::now())),
            )))
        })?;
        Ok(Some(stale))
    }
}
