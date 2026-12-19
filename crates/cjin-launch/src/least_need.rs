use super::Launch;
use cjin_cases::TestCase;
use std::time::Duration;

#[cfg(test)]
#[path = "least_need_tests.rs"]
mod tests;

impl Launch {
    pub fn least_need(&self, cases: &[(TestCase, Vec<String>)]) -> Duration {
        self.units(cases).iter().map(|(_, unit)| self.need(unit)).min().unwrap_or(Duration::ZERO)
    }
}
