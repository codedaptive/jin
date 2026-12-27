use crate::{kept_on_silent::kept_on_silent, no_answer_state::no_answer_state, pause_before_ask::pause_before_ask, said_on_bound::said_on_bound, CliTing};
use cjin_ting::NotReady;
use std::collections::BTreeSet;
use std::process::Child;
use std::time::Instant;

impl CliTing {
    pub(crate) fn wait_ready(&self, until: Instant, left_out: &BTreeSet<String>) -> Result<(), NotReady> {
        let mut sync = None;
        let mut said = None;
        let answer = self.poll_ready(until, &mut sync, left_out, &mut said);
        if let Some((child, family)) = sync.take() {
            if self.must_end() {
                crate::stop_sync::stop_sync(child, family);
            } else {
                self.watch_sync(child, family, Some(self.within(until)));
            }
        }
        answer.map_err(|state| said_on_bound(state, said.take()))
    }

    fn poll_ready(
        &self,
        until: Instant,
        sync: &mut Option<(Child, cjin_runner::Family)>,
        left_out: &BTreeSet<String>,
        said: &mut Option<String>,
    ) -> Result<(), NotReady> {
        let end = self.within(until);
        let mut last = None;
        loop {
            let (answer, gap, count, said_now) = self.status_read(Some(until));
            if let Some(parts) = said_now {
                *said = (!parts.is_empty()).then(|| parts.join(", "));
            }
            let state = match answer {
                Ok(()) => return Ok(()),
                Err(NotReady::Stale(why)) => match self.after_stale(why, until, count, sync, left_out)? {
                    None => return Ok(()),
                    Some(stale) => stale,
                },
                Err(silent) if no_answer_state(&silent) => kept_on_silent(last.take(), silent),
                Err(state) if self.asks_again(&state, gap, until) => state,
                Err(error) => return Err(error),
            };
            if !pause_before_ask(end) {
                return Err(self.cut_or(Some(until), state));
            }
            last = Some(state);
        }
    }
}
