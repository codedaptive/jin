#[cfg(test)]
#[path = "take_fatal_tests.rs"]
mod tests;

use crate::{failure::Failure, outcome::Left};
use cjin_cases::{TestCase, ToolFault};
use cjin_report::Report;
use cjin_runner::{FatalReach, RunError, TestRun};
use std::sync::PoisonError;
use std::time::Instant;

impl Left {
    pub(crate) fn take_fatal(&mut self, case: &TestCase, error: RunError, report: &mut Report) -> Result<Option<TestRun>, ()> {
        let line = error.fatal_line().ok_or(())?;
        let every = match FatalReach::of(&line) {
            FatalReach::Root => {
                if self.build_failed.is_some() { report.findings.push(line.strip_prefix("1:").unwrap_or(&line).to_owned()); } else { self.build_failed = Some(line); }
                return Ok(None);
            }
            FatalReach::Runner => false,
            FatalReach::EveryLaunch => true,
        };
        let met = error.faults.first();
        let returned = || self.returned.lock().unwrap_or_else(PoisonError::into_inner).get(&case.id).copied();
        let at = met.map(|met| met.met).or_else(returned).unwrap_or_else(Instant::now);
        let fault = met.map(|met| met.fault.clone()).or_else(|| ToolFault::from_text(&line));
        let failure = Failure { line, at: Some(at), fault };
        if !every {
            self.scoped.push(failure);
            return Ok(None);
        }
        self.result = Err(failure);
        Err(())
    }
}
