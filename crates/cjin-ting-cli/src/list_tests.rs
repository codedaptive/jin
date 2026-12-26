use crate::{first_stop::first_stop, idle_pause::idle_pause, incomplete_index::incomplete_index, no_answer::no_answer, parse_tests, pause_before_ask::pause_before_ask, status_work::StatusWork, CliTing};
use cjin_ting::{NotReady, NotYetWhy, StopKind, TestListing, TingError};
use std::collections::BTreeSet;
use std::process::Child;
use std::sync::PoisonError;
use std::time::Instant;

type Listed = Result<(TestListing, Option<NotReady>), TingError>;

impl CliTing {
    pub(crate) fn list_tests(&self, until: Option<Instant>, left_out: &BTreeSet<String>) -> Listed {
        let mut slot = None;
        let answer = self.list_tests_with_slot(until, &mut slot, left_out);
        if let Some((child, family)) = slot {
            if self.must_end() {
                crate::stop_sync::stop_sync(child, family);
            } else {
                self.watch_sync(child, family, until.map(|until| self.within(until)));
            }
        }
        answer
    }

    fn list_tests_with_slot(
        &self,
        until: Option<Instant>,
        slot: &mut Option<(Child, cjin_runner::Family)>,
        left_out: &BTreeSet<String>,
    ) -> Listed {
        let ask = || self.run(&["tests", "--json", "-p"], None, until);
        let mut output = ask()?;
        loop {
            let answer = parse_tests(&output, left_out);
            if !matches!(answer, Err(TingError::NotReady(NotReady::Incomplete(_)))) || !incomplete_index(&output) {
                return answer;
            }
            let (kept, ask_again) = self.kept_or_ask_again(answer, until, slot, left_out)?;
            if !ask_again {
                return kept;
            }
            output = match ask() {
                Err(error) if no_answer(&error) => return kept,
                result => result?,
            };
        }
    }

    fn kept_or_ask_again(
        &self,
        answer: Listed,
        until: Option<Instant>,
        slot: &mut Option<(Child, cjin_runner::Family)>,
        left_out: &BTreeSet<String>,
    ) -> Result<(Listed, bool), TingError> {
        let not_yet = |why| Err(TingError::NotYet { folder: self.top.clone(), why });
        let after_pause = |kept: Listed| match until {
            Some(until) if pause_before_ask(self.within(until)) => (kept, true),
            Some(_) => (kept.map_err(|error| self.cut_or(until, error)), false),
            None => (kept, false),
        };
        let work = match self.in_flight(until.map(|u| u + crate::PAUSE)) {
            Err(stop) if first_stop(cjin_runner::stop_requested_at(), self.deadline, until) == Some(StopKind::Told) => return Err(stop),
            Err(_) => StatusWork::Unread,
            Ok(work) => work,
        };
        Ok(match work {
            StatusWork::Stale(by, why) => {
                if self.catch_up_by_slot(by, why, until, slot, left_out)? {
                    (not_yet(NotYetWhy::Building), true)
                } else {
                    after_pause(not_yet(NotYetWhy::Building))
                }
            }
            StatusWork::Unread => after_pause(not_yet(NotYetWhy::Building)),
            StatusWork::Busy(why) => {
                self.work_shown();
                after_pause(not_yet(why))
            }
            StatusWork::Idle => {
                let clock = *self.idle.lock().unwrap_or_else(PoisonError::into_inner);
                match idle_pause(clock, self.idle_floor, Instant::now(), until) {
                    Some(_) => after_pause(answer),
                    None => (answer, false),
                }
            }
            StatusWork::Failed => (answer, false),
        })
    }
}
