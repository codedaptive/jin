use super::CallStore;
use cjin_runner::{Ending, RunError, TestRun};

impl CallStore<'_> {
    pub(crate) fn ended(&self, runs: Vec<TestRun>) -> Result<Vec<TestRun>, RunError> {
        let Some(met) = self.failure_or_refusal() else { return Ok(runs) };
        self.named.store(true, std::sync::atomic::Ordering::Release);
        Err(RunError::from(Ending::Fatal(met.cause.clone()))
            .with_fault(Some(met))
            .with_kept(runs.into_iter().map(Some).collect()))
    }
}

#[cfg(test)]
#[path = "ended_tests.rs"]
mod tests;
