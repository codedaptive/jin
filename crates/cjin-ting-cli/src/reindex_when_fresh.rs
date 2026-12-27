use crate::{catch_up_error::CatchUpError, index_once::index_once, kept_on_no_answer::kept_on_no_answer, no_answer_state::no_answer_state, pause_before_ask::pause_before_ask, reindex::REINDEX_RECOMMENDED, round_up_secs::round_up_secs, said_on_catch_up::said_on_catch_up, said_update::said_update, CliTing};
use cjin_ting::{NotReady, TingError};
use std::collections::BTreeSet;
use std::process::Child;
use std::time::Instant;

impl CliTing {
    pub(crate) fn reindex_when_fresh(
        &self,
        until: Instant,
        slot: &mut Option<(Child, cjin_runner::Family)>,
        left_out: &BTreeSet<String>,
    ) -> Result<(), CatchUpError> {
        self.ask_until(until, Some(until))?;
        let mut said = None;
        self.poll_fresh(until, slot, left_out, &mut said)
            .map_err(|error| said_on_catch_up(error, said.take()))
    }

    fn poll_fresh(
        &self,
        until: Instant,
        slot: &mut Option<(Child, cjin_runner::Family)>,
        left_out: &BTreeSet<String>,
        said: &mut Option<String>,
    ) -> Result<(), CatchUpError> {
        let end = self.within(until);
        let unchanged = |state| CatchUpError::Unchanged(TingError::from(state));
        let mut indexing = false;
        let mut last: Option<CatchUpError> = None;
        loop {
            let (answer, gap, count, said_now) = self.status_read(Some(until));
            said_update(said, said_now);
            let mut behind = false;
            let state = match answer {
                Ok(()) => return Ok(()),
                Err(NotReady::Stale(why)) if why == REINDEX_RECOMMENDED => index_once(self, until, slot, &mut indexing)?,
                Err(NotReady::Stale(_)) if !left_out.is_empty()
                    && self.stale_left_out(count, until, left_out).map_err(CatchUpError::Unchanged)? => return Ok(()),
                Err(stale @ NotReady::Stale(_)) => {
                    behind = true;
                    unchanged(stale)
                }
                Err(silent) if no_answer_state(&silent) => kept_on_no_answer(last.take(), unchanged(silent)),
                Err(state) if self.asks_again(&state, gap, until) => unchanged(state),
                Err(state) => return Err(unchanged(state)),
            };
            if !pause_before_ask(end) {
                return Err(self.cut_or(Some(until), state));
            }
            if behind {
                self.ensure_sync(slot).map_err(CatchUpError::Unchanged)?;
                let lasts = round_up_secs(end.saturating_duration_since(Instant::now()));
                self.poll_checkpoint(until, Some(until), lasts, slot, left_out).map_err(|error| kept_on_no_answer(Some(state.clone()), error))?;
            }
            last = Some(state);
        }
    }
}
