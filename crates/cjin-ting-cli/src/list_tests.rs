use crate::{incomplete_index::incomplete_index, parse_tests, CliTing};
use cjin_ting::{NotReady, NotYetWhy, TestFile, TingError};
use std::time::Instant;

impl CliTing {
    pub(crate) fn list_tests(&self, until: Option<Instant>) -> Result<Vec<TestFile>, TingError> {
        let output = self.run(&["tests", "--json", "-p"], None, until)?;
        match parse_tests(&output) {
            Err(TingError::NotReady(NotReady::Incomplete(_))) if incomplete_index(&output) && self.in_flight(until) => {
                Err(TingError::NotYet { folder: self.top.clone(), why: NotYetWhy::Building })
            }
            answer => answer,
        }
    }
}
