use super::{cargo_versions::cargo_versions, rustc_answer::RUSTC_ANSWER, Cargo};
use cjin_cases::RunnerConfig;

impl Cargo<'_> {
    pub(super) fn learned_versions(&self, runner: &RunnerConfig) -> Option<Vec<(String, String)>> {
        if !self.ran.lock().unwrap_or_else(|e| e.into_inner()).contains(&runner.name) {
            return None;
        }
        let asked = self.asked.lock().unwrap_or_else(|e| e.into_inner());
        common_versions(RUSTC_ANSWER.get().map(String::as_str), runner, &asked)
    }
}

fn common_versions(
    rustc: Option<&str>, runner: &RunnerConfig,
    asked: &std::collections::HashMap<String, Result<String, String>>,
) -> Option<Vec<(String, String)>> {
    let mut versions = runner.roots.iter().filter_map(|root| asked.get(&root.path))
        .map(|answer| cargo_versions(rustc, Some(answer.as_deref().ok()?)));
    let first = versions.next()??;
    versions.all(|v| v.as_ref() == Some(&first)).then_some(first)
}

#[cfg(test)]
#[path = "learned_versions_tests.rs"]
mod tests;
