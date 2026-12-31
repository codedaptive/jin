use super::Forgetting;
use crate::{saved_outcome, test_kind, RunnerKinds, SavedRun, SKIPPED};

impl<'a> Forgetting<'a> {
    pub fn replacing(kinds: &RunnerKinds, runs: &[SavedRun], test: &str, key: &str, kept: &'a [String]) -> Self {
        let held = runs.iter().rfind(|run| run.test == test && run.key == key);
        let only_passes = held.is_some_and(|run| saved_outcome(test_kind(kinds, run.test), run.outcome, run.test, run.output) == SKIPPED);
        Self { kept, only_passes, leaves_unread: false }
    }
}
