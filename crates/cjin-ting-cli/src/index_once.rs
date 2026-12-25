use crate::{catch_up_error::CatchUpError, reindex::REINDEX_RECOMMENDED, CliTing};
use cjin_ting::{NotReady, TingError};
use std::process::Child;
use std::sync::atomic::Ordering::Acquire;
use std::time::Instant;

pub(crate) fn index_once(
    ting: &CliTing,
    until: Instant,
    slot: &mut Option<(Child, cjin_runner::Family)>,
    indexing: &mut bool,
) -> Result<CatchUpError, CatchUpError> {
    let state = CatchUpError::Unchanged(TingError::NotReady(NotReady::Stale(REINDEX_RECOMMENDED.into())));
    if *indexing {
        return Ok(state);
    }
    if Instant::now() >= ting.within(until) {
        return Err(ting.cut_or(Some(until), state));
    }
    match ting.ensure_index(slot) {
        Ok(true) => {
            *indexing = true;
            Ok(state)
        }
        Ok(false) if ting.indexed.load(Acquire) => Err(state),
        Ok(false) => Ok(state),
        Err(error) => Err(CatchUpError::Unchanged(error)),
    }
}
