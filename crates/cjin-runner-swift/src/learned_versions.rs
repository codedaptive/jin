use crate::{swift_version::swift_version, Swift};
use cjin_cases::RunnerConfig;

impl Swift<'_> {
    pub(crate) fn learned_versions(&self, runner: &RunnerConfig) -> Option<Vec<(String, String)>> {
        if !self.ran.lock().unwrap_or_else(|e| e.into_inner()).contains(&runner.name) {
            return None;
        }
        let versions = self.versions.lock().unwrap_or_else(|e| e.into_inner());
        common_version(versions.iter().filter(|((name, _), _)| name == &runner.name)
            .map(|(_, answer)| answer.as_deref().ok()))
    }
}

fn common_version<'a>(answers: impl Iterator<Item = Option<&'a str>>) -> Option<Vec<(String, String)>> {
    let mut parsed = answers.map(|answer| answer.and_then(swift_version));
    let first = parsed.next()??;
    parsed.all(|v| v.as_ref() == Some(&first)).then_some(first)
}

#[cfg(test)]
#[path = "learned_versions_tests.rs"]
mod tests;
