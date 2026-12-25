use crate::{catch_up_by::CatchUpBy, CliTing};
use cjin_ting::TingError;
use std::collections::BTreeSet;
use std::process::Child;
use std::sync::atomic::Ordering::Acquire;

impl CliTing {
    pub(crate) fn catch_up_by_slot(
        &self,
        by: CatchUpBy,
        slot: &mut Option<(Child, cjin_runner::Family)>,
    ) -> Result<bool, TingError> {
        match by {
            CatchUpBy::Index => self.ensure_index(slot),
            CatchUpBy::Sync if self.synced.load(Acquire) || self.indexed.load(Acquire) => Ok(false),
            CatchUpBy::Sync => {
                self.catch_up(&BTreeSet::new())?;
                Ok(self.synced.load(Acquire))
            }
        }
    }
}
