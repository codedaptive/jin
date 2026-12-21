use crate::{incomplete_index::incomplete_index, parse_tests, pause_before_ask::pause_before_ask, status_work::StatusWork, CliTing};
use cjin_ting::{NotReady, NotYetWhy, TestListing, TingError};
use std::time::Instant;

impl CliTing {
    pub(crate) fn list_tests(&self, until: Option<Instant>) -> Result<(TestListing, Option<NotReady>), TingError> {
        let ask = || self.run(&["tests", "--json", "-p"], None, until);
        let mut output = ask()?;
        loop {
            let answer = parse_tests(&output);
            if !matches!(answer, Err(TingError::NotReady(NotReady::Incomplete(_)))) || !incomplete_index(&output) {
                return answer;
            }
            let status = self.in_flight(until.map(|u| u + crate::PAUSE));
            if matches!(status, StatusWork::Failed) {
                return answer;
            }
            if until.is_some_and(pause_before_ask) {
                match ask() {
                    Err(TingError::NotYet { why: NotYetWhy::Silent(_), .. }) => {}
                    result => {
                        output = result?;
                        continue;
                    }
                }
            }
            if matches!(status, StatusWork::Idle) {
                return answer;
            }
            break;
        }
        Err(TingError::NotYet { folder: self.top.clone(), why: NotYetWhy::Building })
    }
}
