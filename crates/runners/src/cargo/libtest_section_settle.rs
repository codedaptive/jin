use super::libtest_section::LibtestSection;
use crate::TestOutcome::{self, Failed, Passed};

type Settlement = (String, TestOutcome, Option<&'static str>, (usize, usize));

impl LibtestSection {
    pub(crate) fn settle(&mut self) -> Vec<Settlement> {
        let mut counts = self.read;
        for (name, _) in &self.waiting {
            if self.listed.contains(name) {
                counts.1 += 1;
            } else {
                counts.0 += 1;
            }
        }
        self.read.1 = counts.1;
        let message = match self.summary {
            Some(summary) if summary == counts => {
                self.read = counts;
                None
            }
            Some(_) => Some("outcome not read: the test result counts do not match the tests read"),
            None => Some("outcome not read: no test result counts for this binary"),
        };
        self.waiting.drain(..).map(|(name, seen)| {
            if self.listed.contains(&name) {
                (name, Failed, None, seen)
            } else {
                (name, if message.is_some() { Failed } else { Passed }, message, seen)
            }
        }).collect()
    }
}
