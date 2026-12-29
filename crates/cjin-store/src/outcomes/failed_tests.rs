use crate::{saved_outcome, test_kind, RunnerKinds, SavedRun, SKIPPED};

pub fn failed_tests<'a>(kinds: &RunnerKinds, runs: &[SavedRun<'a>]) -> Vec<&'a str> {
    runs.iter()
        .filter(|run| !matches!(saved_outcome(test_kind(kinds, run.test), run.outcome, run.test, run.output), "pass" | SKIPPED))
        .map(|run| run.test)
        .collect()
}

#[cfg(test)]
#[path = "failed_tests_tests.rs"]
mod tests;
