use crate::{catch_up_by::CatchUpBy, CliTing};
use cjin_ting::{NotReady, TingError};
use std::collections::BTreeSet;
use std::process::Child;
use std::sync::atomic::Ordering::Acquire;
use std::time::Instant;

impl CliTing {
    pub(crate) fn catch_up_by_slot(
        &self,
        by: CatchUpBy,
        why: String,
        until: Option<Instant>,
        slot: &mut Option<(Child, cjin_runner::Family)>,
        left_out: &BTreeSet<String>,
    ) -> Result<bool, TingError> {
        let one_wait = *self.call_end.lock().unwrap_or_else(|e| e.into_inner());
        let end = until.into_iter().chain(one_wait).min();
        let stale = || TingError::NotReady(NotReady::Stale(why.clone()));
        let kept = |error| match self.stale_listing(error) {
            TingError::NotReady(NotReady::NotAsked) => stale(),
            error => error,
        };
        match by {
            CatchUpBy::Index => {
                if let Some(end) = end.filter(|_| !self.indexed.load(Acquire)) {
                    self.ask_until(end, Some(end)).map_err(kept)?;
                }
                match self.ensure_index(slot)? {
                    false if slot.is_none() => Err(stale()),
                    started => Ok(started),
                }
            }
            CatchUpBy::Sync => {
                let synced = self.synced.load(Acquire);
                self.catch_up(end, left_out, false).map_err(kept)?;
                Ok(!synced && self.synced.load(Acquire))
            }
        }
    }
}
