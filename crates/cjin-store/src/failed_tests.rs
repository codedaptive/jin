use crate::{saved_outcome, SavedRun, SKIPPED};

pub fn failed_tests<'a>(runs: &[SavedRun<'a>]) -> Vec<&'a str> {
    runs.iter()
        .filter(|run| !matches!(saved_outcome(run.outcome, run.test, run.output), "pass" | SKIPPED))
        .map(|run| run.test)
        .collect()
}

#[cfg(test)]
#[path = "failed_tests_tests.rs"]
mod tests;
