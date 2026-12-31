use super::Forgetting;
use crate::SavedRun;

impl<'a> Forgetting<'a> {
    pub fn replacing(runs: &[SavedRun], test: &str, kept: &'a [String]) -> Self {
        let only_passes = runs.iter().rfind(|run| run.test == test)
            .is_some_and(|run| crate::decided_outcome(run.outcome, run.output) == crate::SKIPPED);
        Self { kept, only_passes }
    }
}
