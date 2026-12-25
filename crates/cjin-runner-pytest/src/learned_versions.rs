use crate::{Pytest, RunnerConfig};

type Versions = Option<Vec<(String, String)>>;

impl Pytest<'_> {
    pub(crate) fn learned_versions(&self, runner: &RunnerConfig, root: &str) -> Versions {
        let learned = self.versions.lock().unwrap_or_else(|e| e.into_inner());
        learned.get(&(runner.name.clone(), root.to_owned())).cloned().flatten()
    }
}
