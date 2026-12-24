use crate::{catch_up_by::CatchUpBy, idle_pause::idle_pause, incomplete_index::incomplete_index, parse_tests, pause_before_ask::pause_before_ask, status_work::StatusWork, CliTing};
use cjin_ting::{NotReady, NotYetWhy, TestListing, TingError};
use std::process::Child;
use std::time::Instant;

impl CliTing {
    pub(crate) fn list_tests(&self, until: Option<Instant>) -> Result<(TestListing, Option<NotReady>), TingError> {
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
    ) -> Result<(TestListing, Option<NotReady>), TingError> {
        let ask = || self.run(&["tests", "--json", "-p"], None, until);
        let mut output = ask()?;
        let not_yet = |why| Err(TingError::NotYet { folder: self.top.clone(), why });
        let mut caught_up = None;
        let mut work_seen = false;
        loop {
            let answer = parse_tests(&output);
            if !matches!(answer, Err(TingError::NotReady(NotReady::Incomplete(_)))) || !incomplete_index(&output) {
                return answer;
            }
            let (kept, ask_again) = match self.in_flight(until.map(|u| u + crate::PAUSE)) {
                StatusWork::Stale(by) if caught_up.is_none() => {
                    caught_up = Some(Instant::now());
                    match by {
                        CatchUpBy::Sync => self.catch_up(&std::collections::BTreeSet::new())?,
                        CatchUpBy::Index => {
                            self.ensure_index(slot)?;
                        }
                    }
                    (not_yet(NotYetWhy::Building), true)
                }
                StatusWork::Stale(_) | StatusWork::Unread => {
                    (not_yet(NotYetWhy::Building), until.is_some_and(pause_before_ask))
                }
                StatusWork::Busy(why) => {
                    work_seen |= caught_up.is_some();
                    (not_yet(why), until.is_some_and(pause_before_ask))
                }
                StatusWork::Idle => match idle_pause(caught_up, work_seen, Instant::now(), until) {
                    Some(end) => (answer, pause_before_ask(end)),
                    None => return answer,
                },
                StatusWork::Failed => return answer,
            };
            if !ask_again {
                return kept;
            }
            output = match ask() {
                Err(TingError::NotYet { why: NotYetWhy::Silent(_), .. }) => return kept,
                result => result?,
            };
        }
    }
}
