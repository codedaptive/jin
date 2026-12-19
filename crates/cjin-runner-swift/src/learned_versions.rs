use crate::{swift_version::swift_version, Swift};
use cjin_cases::RunnerConfig;

impl Swift<'_> {
    pub(crate) fn learned_versions(&self, runner: &RunnerConfig) -> Option<Vec<(String, String)>> {
        if !self.ran.lock().unwrap_or_else(|e| e.into_inner()).contains(&runner.name) {
            return None;
        }
        let versions = self.versions.lock().unwrap_or_else(|e| e.into_inner());
        cjin_runner::agreed_versions(versions.iter().filter(|((name, _), _)| name == &runner.name)
            .map(|(_, answer)| answer.as_deref().ok().and_then(swift_version)))
    }
}
