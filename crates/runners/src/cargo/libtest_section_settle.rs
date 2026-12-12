use super::libtest_section::LibtestSection;
use crate::TestOutcome::{self, Failed, Passed};

type Settlement = (String, TestOutcome, Option<&'static str>, (usize, usize));

impl LibtestSection {
    pub(crate) fn settle(&mut self, binary_failed: Option<u64>) -> Vec<Settlement> {
        let mut counts = self.read;
        for (name, _) in &self.waiting {
            if self.listed.contains(name) {
                counts.1 += 1;
            } else {
                counts.0 += 1;
            }
        }
        self.read.1 = counts.1;
        let (outcome, message) = match binary_failed {
            _ if self.summary == Some(counts) => {
                self.read = counts;
                (Passed, None)
            }
            Some(failed) => (
                if failed == 0 { Passed } else { Failed },
                Some("outcome not read: the test result counts do not match the tests read"),
            ),
            None => (Failed, Some("outcome not read: no test result counts for this binary")),
        };
        self.waiting.drain(..).map(|(name, seen)| {
            if self.listed.contains(&name) {
                (name, Failed, None, seen)
            } else {
                (name, outcome, message, seen)
            }
        }).collect()
    }
}
