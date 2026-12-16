//! A declared test file in which the runner lists no test (rulings 45 and 67).
use crate::prove::{Decision, Run};
use crate::scope::within;
use cjin_rows::ABSENT;
use std::collections::BTreeSet;

impl Run<'_> {
    /// One line per new or changed test file that belongs to a node at a level this proof picked tests for, declaring
    /// that level, that a listing made for that node and level holds, and in which no listing names a test: the
    /// file, its level, the listings, and the usual causes. Empty when there is none. A file of another node or of
    /// another level is not judged here, nor one no listing for its node and level holds, nor one such a listing
    /// failed for, nor one that may hold a listed test of its test target that Ting could not place in a file (ruling
    /// 81): its runner says so (`Runner::may_hold`, ruling 89), or cannot say. Any other file of that target is judged.
    pub(crate) fn empty_declared(&self) -> Vec<String> {
        let listed: BTreeSet<&str> = self.listed.values().flatten().map(|l| l.file.as_str()).collect();
        let unplaced: Vec<&crate::cases::Listed> = self.listed.values().flatten().filter(|l| l.file.ends_with('/')).collect();
        let held = |file: &str| unplaced.iter().filter(|l| within(&[l.file.trim_end_matches('/').to_string()], file)).any(|l| {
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
                if !judged.insert(file) || self.scope.states.file(file) == ABSENT || listed.contains(file.as_str()) || held(file) {
                    continue;
                }
                let holding: Vec<&String> = self.wants.get(&(id.clone(), level.clone())).into_iter().flatten()
                    .filter(|source| source.split_once(':').is_some_and(|(_, target)| within(&[target.to_string()], file)))
                    .collect();
                if holding.is_empty() || holding.iter().any(|source| self.failed.contains(*source)) {
                    continue;
                }
                let sources: Vec<&str> = holding.iter().map(|s| s.as_str()).collect();
                lines.push(format!(
                    "{file} declares level {level}, but the runner lists no test in it (listed: {}). Usual causes: it is not wired \
                     into the build (Rust: a file under src/ or in a folder under tests/ needs a `mod` line in the module above it), \
                     the runner's collector does not match it (pytest collects test_*.py and *_test.py), or every test in it is \
                     ignored. Fix one of three ways: give it a test the runner lists; remove the declaration line \
                     (codechi:test {level}) if this file is a helper that holds no test; or delete the file.",
                    sources.join(", ")
                ));
            }
        }
        lines
    }
}
