use super::{Cargo, TestCase, TestKind};
use cjin_cases::RunnerConfig;
use std::collections::{BTreeMap, BTreeSet};

impl Cargo<'_> {
    pub(super) fn plan_placed(&self, runner: &RunnerConfig, root: &str, ids: &[String]) -> Vec<String> {
        let mut seen = BTreeSet::new();
        let mut harnesses = BTreeMap::new();
        let mut asked = Vec::new();
        let mut unknown = Vec::new();
        for case in ids.iter().filter_map(|id| TestCase::parse(id, runner)) {
            let TestKind::Cargo { root: package, kind, target, .. } = case.kind else { continue };
            if kind == "doc" { continue; }
            if package != root {
                unknown.push(case.id);
                continue;
            }
            let harness = format!("{kind}/{target}");
            if seen.insert(harness.clone()) {
                if let Some((files, source)) = self.kept_compiled(root, &harness) {
                    self.kept_sources.lock().unwrap_or_else(|e| e.into_inner())
                        .insert((package, harness.clone()), source);
                    harnesses.insert(harness.clone(), files);
                }
            }
            if harnesses.contains_key(&harness) {
                asked.push(case.id);
            } else {
                unknown.push(case.id);
            }
        }
        if self.place(runner, &asked, &harnesses).is_err() {
            unknown.extend(asked);
        }
        unknown
    }
}

#[cfg(test)]
#[path = "plan_places_tests.rs"]
mod tests;
