use crate::outcome::Left;
use cjin_cases::TestCase;
use cjin_runner::{RunError, TestRun};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

type Missing = Arc<[(usize, String)]>;

#[derive(Default)]
pub(crate) struct AttemptLeft(Mutex<BTreeMap<usize, Missing>>);

impl AttemptLeft {
    pub(crate) fn note(&self, unit: &[&TestCase], outcome: &Result<Vec<TestRun>, RunError>) {
        let recorded = |at: usize| match outcome {
            Ok(runs) => at < runs.len(),
            Err(error) => error.kept.get(at).is_some_and(Option::is_some),
        };
        let missing: Missing = unit.iter().enumerate()
            .filter(|(at, _)| !recorded(*at))
            .map(|(_, case)| (Left::occurrence(case), case.id.clone()))
            .collect();
        let mut left = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        for case in unit {
            let own = Left::occurrence(case);
            if missing.is_empty() {
                left.remove(&own);
            } else {
                left.insert(own, Arc::clone(&missing));
            }
        }
    }

    pub(crate) fn take(&self, case: &TestCase) -> Vec<String> {
        let own = Left::occurrence(case);
        let missing = self.0.lock().unwrap_or_else(PoisonError::into_inner).remove(&own).unwrap_or_default();
        missing.iter().filter(|(at, _)| *at != own).map(|(_, id)| id.clone()).collect()
    }
}

#[cfg(test)]
#[path = "attempt_left_tests.rs"]
mod tests;
