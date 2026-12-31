use crate::{swift_version::swift_version, Swift};
use cjin_cases::RunnerConfig;
use std::path::Path;

impl Swift<'_> {
    pub(crate) fn asked_versions(&self, runner: &RunnerConfig, root: &Path) -> Option<Vec<(String, String)>> {
        self.versions.lock().unwrap_or_else(|e| e.into_inner())
            .get(&(runner.name.clone(), cjin_cases::normal_path(&root.to_string_lossy())))?
            .as_deref().ok().and_then(swift_version)
    }
}
