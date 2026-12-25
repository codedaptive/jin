use crate::{Pytest, RunnerConfig};

type Versions = Option<Vec<(String, String)>>;

impl Pytest<'_> {
    pub(crate) fn learn_versions(&self, runner: &RunnerConfig, root: String, run: Versions) {
        let mut learned = self.versions.lock().unwrap_or_else(|e| e.into_inner());
        let key = (runner.name.clone(), root);
        let merged = merged(learned.get(&key), run);
        learned.insert(key, merged);
    }
}

fn merged(kept: Option<&Versions>, run: Versions) -> Versions {
    match kept {
        None => run,
        Some(kept) if *kept == run => run,
        Some(_) => None,
    }
}

#[cfg(test)]
#[path = "learn_versions_tests.rs"]
mod learn_versions_tests;
