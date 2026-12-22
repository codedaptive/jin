use crate::{catch_up_by::CatchUpBy, incomplete_index::incomplete_index, parse_tests, pause_before_ask::pause_before_ask, status_work::StatusWork, CliTing};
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
        let mut caught_up = false;
        loop {
            let answer = parse_tests(&output);
            if !matches!(answer, Err(TingError::NotReady(NotReady::Incomplete(_)))) || !incomplete_index(&output) {
                return answer;
            }
            let work = self.in_flight(until.map(|u| u + crate::PAUSE));
            let (why, retry_now) = match work {
                StatusWork::Stale(by) if !caught_up => {
                    match by {
                        CatchUpBy::Sync => self.catch_up(&std::collections::BTreeSet::new())?,
                        CatchUpBy::Index => {
                            self.ensure_index(slot)?;
                        }
                    }
                    caught_up = true;
                    (NotYetWhy::Building, true)
                }
                StatusWork::Stale(_) => (NotYetWhy::Building, false),
                StatusWork::Busy(why) => (why, false),
                StatusWork::Idle | StatusWork::Failed => return answer,
            };
            if retry_now || until.is_some_and(pause_before_ask) {
                match ask() {
                    Err(TingError::NotYet { why: NotYetWhy::Silent(_), .. }) => {}
                    result => {
                        output = result?;
                        continue;
                    }
                }
            }
            return Err(TingError::NotYet { folder: self.top.clone(), why });
        }
    }
}
