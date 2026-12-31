use crate::builds_from_once::BuildsFromOnce;
use crate::prove::{Decision, Run};
use cjin_cases::path_within;
use cjin_discovery::path_of;
use cjin_rows::ABSENT;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(crate) fn empty_declared(&self) -> Vec<String> {
        let listed: BTreeSet<&str> = self.listed.values().flatten().map(|l| l.file.as_str()).collect();
        let unplaced: Vec<&crate::cases::Listed> = self.listed.values().flatten().filter(|l| l.file.ends_with('/')).collect();
        let once = BuildsFromOnce::new(self.world.config, self.world.runners);
        let held = |file: &str| unplaced.iter().filter(|l| self.target_contains(&once, &l.case, &[l.file.trim_end_matches('/').to_string()], file)).any(|l| {
            let kind = self.world.config.runner(&l.case.runner).map_or("", |r| r.kind.as_str());
            self.world.runners.runner(kind).may_hold(&l.case, file).unwrap_or(true)
        });
        let mut judged = BTreeSet::new();
        let mut lines = Vec::new();
        for ((id, level), changed) in &self.scope.changed {
            if !matches!(self.decided.get(&(id.clone(), level.clone())), Some(Decision::Picked(_))) {
                continue;
            }
            for file in changed.files.iter().filter(|file| self.scope.owns(id, level, file)) {
                if !judged.insert(file) || self.unreadable_files.contains(file) || self.uncollected_files.contains(file)
                    || self.scope.states.file(file) == ABSENT || listed.contains(file.as_str()) || held(file) {
                    continue;
                }
                let holding: Vec<&String> = self.wants.get(&(id.clone(), level.clone())).into_iter().flatten()
                    .filter(|source| path_of(source).is_some_and(|target| path_within(target, file)))
                    .collect();
                if holding.is_empty() || holding.iter().any(|source| self.failed.contains(*source) || self.temp_sources.contains(*source)) {
                    continue;
                }
                let sources: Vec<&str> = holding.iter().map(|s| s.as_str()).collect();
                lines.push(format!(
                    "{file} declares level {level}, but the runner lists no test in it (listed: {}). Usual causes: it is not wired \
                     into the build (Rust: a file under src/ or in a folder under tests/ needs a `mod` line in the module above it), \
                     the runner's collector does not match it (pytest collects test_*.py and *_test.py), every test in it is \
                     ignored, or its test target needs features its package does not turn on by default (turn the feature on by default for Jin to prove them). Fix one of three ways: \
                     give it a test the runner lists; remove the declaration line (codechi:test {level}) if this file is a helper \
                     that holds no test; or delete the file.",
                    sources.join(", ")
                ));
            }
        }
        lines
    }
}
