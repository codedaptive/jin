use super::Launch;
use cjin_cases::TestCase;

#[cfg(test)]
#[path = "file_runs_tests.rs"]
mod tests;

impl Launch {
    pub fn file_runs<'c>(&self, cases: &'c [(TestCase, Vec<String>)]) -> Vec<Vec<&'c TestCase>> {
        self.units(cases).into_iter().map(|(_, run)| run).collect()
    }
}
