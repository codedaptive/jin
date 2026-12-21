use crate::{incomplete_index::incomplete_index, parse_tests, pause_before_ask::pause_before_ask, CliTing};
use cjin_ting::{NotReady, NotYetWhy, TestFile, TingError};
use std::time::Instant;

impl CliTing {
    pub(crate) fn list_tests(&self, until: Option<Instant>) -> Result<Vec<TestFile>, TingError> {
        let ask = || self.run(&["tests", "--json", "-p"], None, until);
        let mut output = ask()?;
        loop {
            match parse_tests(&output) {
                Err(TingError::NotReady(NotReady::Incomplete(_))) if incomplete_index(&output) && self.in_flight(until) => {}
                answer => return answer,
            }
            if !until.is_some_and(pause_before_ask) {
                break;
            }
            output = match ask() {
                Err(TingError::NotYet { why: NotYetWhy::Silent(_), .. }) => break,
                result => result?,
            };
        }
        Err(TingError::NotYet { folder: self.top.clone(), why: NotYetWhy::Building })
    }
}
