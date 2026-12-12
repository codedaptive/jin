use super::failures_list_name::failures_list_name;
use super::libtest_line::libtest_line;
use super::libtest_section::LibtestSection;
use super::libtest_summary::libtest_summary;
use crate::TestOutcome;

impl LibtestSection {
    pub(crate) fn read(&mut self, line: &str, at: usize) -> Option<(String, TestOutcome, (usize, usize))> {
        if let Some(name) = failures_list_name(line, &mut self.in_list) {
            if self.copies.is_empty() {
                self.listed.push(name);
            }
            return None;
        }
        if let Some((passed, failed)) = libtest_summary(line) {
            if self.copies.pop().is_none() {
                self.open = false;
                let counts = self.summary.get_or_insert((0, 0));
                counts.0 += passed;
                counts.1 += failed;
            }
            return None;
        }
        if let Some(limit) = running_count(line) {
            if self.open {
                self.copies.push(limit);
            }
            self.open = true;
            return None;
        }
        let result = self.read_test_line(line, at)?;
        match result.1 {
            TestOutcome::Passed => self.read.0 += 1,
            TestOutcome::Failed => self.read.1 += 1,
            TestOutcome::Skipped => {}
        }
        Some(result)
    }

    fn read_test_line(&mut self, line: &str, at: usize) -> Option<(String, TestOutcome, (usize, usize))> {
        if self.copies.is_empty() {
            return libtest_line(line, at, &mut self.waiting);
        }
        let mut waiting = Vec::new();
        let result = libtest_line(line, at, &mut waiting);
        for name in waiting {
            if let Some(remaining) = self.copies.iter_mut().rev().find(|remaining| **remaining > 0) {
                *remaining -= 1;
            } else {
                self.waiting.push(name);
            }
        }
        result
    }
}

fn running_count(line: &str) -> Option<u64> {
    let (count, unit) = line.trim().strip_prefix("running ")?.split_once(' ')?;
    match unit {
        "test" | "tests" => count.parse().ok(),
        _ => None,
    }
}
