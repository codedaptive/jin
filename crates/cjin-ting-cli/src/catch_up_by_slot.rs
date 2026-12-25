use crate::{catch_up_by::CatchUpBy, reindex::REINDEX_RECOMMENDED, CliTing};
use cjin_ting::{NotReady, TingError};
use std::collections::BTreeSet;
use std::process::Child;
use std::sync::atomic::Ordering::Acquire;
use std::time::Instant;

impl CliTing {
    pub(crate) fn catch_up_by_slot(
        &self,
        by: CatchUpBy,
        until: Option<Instant>,
        slot: &mut Option<(Child, cjin_runner::Family)>,
        left_out: &BTreeSet<String>,
    ) -> Result<bool, TingError> {
        match by {
            CatchUpBy::Index => match self.ensure_index(slot)? {
                false if slot.is_none() => Err(TingError::NotReady(NotReady::Stale(REINDEX_RECOMMENDED.into()))),
                started => Ok(started),
            },
            CatchUpBy::Sync => {
                let synced = self.synced.load(Acquire);
                let one_wait = *self.call_end.lock().unwrap_or_else(|e| e.into_inner());
                self.catch_up(until.into_iter().chain(one_wait).min(), left_out, false).map_err(|error| self.stale_listing(error))?;
                Ok(!synced && self.synced.load(Acquire))
            }
        }
    }
}
