use super::failures_list_name::failures_list_name;
use super::libtest_line::libtest_line;
use super::libtest_section::LibtestSection;
use super::libtest_summary::libtest_summary;
use crate::TestOutcome;

impl LibtestSection {
    pub(crate) fn read(&mut self, line: &str, at: usize) -> Option<(String, TestOutcome, (usize, usize))> {
        if let Some(name) = failures_list_name(line, &mut self.in_list) {
            self.listed.push(name);
            return None;
        }
        if let Some((passed, failed)) = libtest_summary(line) {
            let counts = self.summary.get_or_insert((0, 0));
            counts.0 += passed;
            counts.1 += failed;
            return None;
        }
        let result = libtest_line(line, at, &mut self.waiting)?;
        match result.1 {
            TestOutcome::Passed => self.read.0 += 1,
            TestOutcome::Failed => self.read.1 += 1,
            TestOutcome::Skipped => {}
        }
        Some(result)
    }
}
