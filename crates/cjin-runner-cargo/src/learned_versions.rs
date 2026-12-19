use super::{ask_cargo::Answer, cargo_versions::cargo_versions, Cargo};
use cjin_cases::RunnerConfig;

impl Cargo<'_> {
    pub(super) fn learned_versions(&self, runner: &RunnerConfig) -> Option<Vec<(String, String)>> {
        if !self.ran.lock().unwrap_or_else(|e| e.into_inner()).contains(&runner.name) {
            return None;
        }
        let asked = self.asked.lock().unwrap_or_else(|e| e.into_inner());
        common_versions(runner, &asked)
    }
}

fn common_versions(
    runner: &RunnerConfig,
    asked: &std::collections::HashMap<String, Answer>,
) -> Option<Vec<(String, String)>> {
    let mut versions = runner.roots.iter().filter_map(|root| asked.get(&root.path))
        .map(|answer| {
            let (rustc, cargo) = answer.as_ref().ok()?;
            cargo_versions(Some(rustc), Some(cargo))
        });
    let first = versions.next()??;
    versions.all(|v| v.as_ref() == Some(&first)).then_some(first)
}

#[cfg(test)]
#[path = "learned_versions_tests.rs"]
mod tests;
