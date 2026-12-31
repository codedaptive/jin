use crate::builds_from_once::BuildsFromOnce;
use crate::prove::{Decision, Run};
use crate::scope::within;
use cjin_rows::ABSENT;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn empty_declared(&self, left_out: &BTreeMap<String, String>) -> Vec<String> {
        let listed: BTreeSet<&str> = self.listed.values().flatten().map(|l| l.file.as_str()).collect();
        let unplaced: Vec<&crate::cases::Listed> = self.listed.values().flatten().filter(|l| l.file.ends_with('/')).collect();
        let once = BuildsFromOnce::new(self.world);
        let held = |file: &str| unplaced.iter().filter(|l| self.target_contains(&once, &l.case, &[l.file.trim_end_matches('/').to_string()], file)).any(|l| {
            let kind = self.world.config.runner(&l.case.runner).map_or("", |r| r.kind.as_str());
            self.world.runners.runner(kind).may_hold(&l.case, file).unwrap_or(true)
        });
        let mut files = Vec::new();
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
                if left_out.values().any(|folder| match folder.as_str() {
                    "" => !file.contains('/'),
                    folder => cjin_cases::path_within(folder, file),
                }) {
                    files.push(file.as_str());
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
        if !left_out.is_empty() {
            lines.push(left_out_summary(left_out, &files));
        }
        lines
    }
}

fn left_out_summary(left_out: &BTreeMap<String, String>, files: &[&str]) -> String {
    let mut line = format!(
        "{} test {} left out: {}. Each names `required-features` its package does not turn on by default, \
         as `cargo test` with no feature options leaves it out; it is not listed, built or run, and it is never a fault.",
        left_out.len(),
        if left_out.len() == 1 { "target was" } else { "targets were" },
        left_out.keys().map(String::as_str).collect::<Vec<_>>().join(", ")
    );
    if !files.is_empty() {
        line.push_str(&format!(" {} may be in one of them, so the runner lists no test in it.", files.join(", ")));
    }
    line
}
