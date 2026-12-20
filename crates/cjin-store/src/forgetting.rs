use crate::{SavedRun, SKIPPED};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Forgetting<'a> {
    kept: &'a [String],
    only_passes: bool,
}

impl<'a> Forgetting<'a> {
    pub fn all() -> Self {
        Self { kept: &[], only_passes: false }
    }

    pub fn replacing(runs: &[SavedRun], test: &str, kept: &'a [String]) -> Self {
        Self {
            kept,
            only_passes: runs.iter().rfind(|run| run.test == test).is_some_and(|run| run.outcome == SKIPPED),
        }
    }

    pub fn forgets(&self, id: &str, outcome: &str) -> bool {
        !self.kept.iter().any(|k| k == id) && (!self.only_passes || outcome == "pass")
    }
}
