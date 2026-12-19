use crate::{Pytest, RunnerConfig};

impl Pytest<'_> {
    pub(super) fn learned_versions(&self, runner: &RunnerConfig) -> Option<Vec<(String, String)>> {
        let versions = self.versions.lock().unwrap_or_else(|e| e.into_inner());
        cjin_runner::agreed_versions(versions.get(&runner.name)?.iter().cloned())
    }
}
