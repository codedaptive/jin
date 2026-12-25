use crate::{idle_pause::idle_pause, incomplete_index::incomplete_index, parse_tests, pause_before_ask::pause_before_ask, status_work::StatusWork, CliTing};
use cjin_ting::{NotReady, NotYetWhy, TestListing, TingError};
use std::process::Child;
use std::sync::PoisonError;
use std::time::Instant;

type Listed = Result<(TestListing, Option<NotReady>), TingError>;

impl CliTing {
    pub(crate) fn list_tests(&self, until: Option<Instant>) -> Listed {
        let mut slot = None;
        let answer = self.list_tests_with_slot(until, &mut slot);
        if let Some((child, family)) = slot {
            if self.must_end() {
                crate::stop_sync::stop_sync(child, family);
            } else {
                self.watch_sync(child, family, until);
            }
        }
        answer
    }

    fn list_tests_with_slot(
        &self,
        until: Option<Instant>,
        slot: &mut Option<(Child, cjin_runner::Family)>,
    ) -> Listed {
        let ask = || self.run(&["tests", "--json", "-p"], None, until);
        let mut output = ask()?;
        loop {
            let answer = parse_tests(&output);
            if !matches!(answer, Err(TingError::NotReady(NotReady::Incomplete(_)))) || !incomplete_index(&output) {
                return answer;
            }
            let (kept, ask_again) = self.kept_or_ask_again(answer, until, slot)?;
            if !ask_again {
                return kept;
            }
            output = match ask() {
                Err(TingError::NotYet { why: NotYetWhy::Silent(_), .. }) => return kept,
                result => result?,
            };
        }
    }

    fn kept_or_ask_again(
        &self,
        answer: Listed,
        until: Option<Instant>,
        slot: &mut Option<(Child, cjin_runner::Family)>,
    ) -> Result<(Listed, bool), TingError> {
        let not_yet = |why| Err(TingError::NotYet { folder: self.top.clone(), why });
        Ok(match self.in_flight(until.map(|u| u + crate::PAUSE)) {
            StatusWork::Stale(by) => {
                let started = self.catch_up_by_slot(by, slot)?;
                (not_yet(NotYetWhy::Building), started || until.is_some_and(pause_before_ask))
            }
            StatusWork::Unread => (not_yet(NotYetWhy::Building), until.is_some_and(pause_before_ask)),
            StatusWork::Busy(why) => {
                self.work_shown();
                (not_yet(why), until.is_some_and(pause_before_ask))
            }
            StatusWork::Idle => {
                let clock = *self.idle.lock().unwrap_or_else(PoisonError::into_inner);
                (answer, idle_pause(clock, Instant::now(), until).is_some_and(pause_before_ask))
            }
            StatusWork::Failed => (answer, false),
        })
    }
}
