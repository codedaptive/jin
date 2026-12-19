use super::ask_ting::{Paths, ask_ting};
use super::place_names::{segment, shared_names};
use super::Cargo;
use cjin_cases::{path_within, RunnerConfig, TestCase, TestKind};
use std::collections::{BTreeMap, BTreeSet};

impl Cargo<'_> {
    pub(super) fn place(&self, runner: &RunnerConfig, ids: &[String], harnesses: &BTreeMap<String, BTreeSet<String>>) -> Result<(), String> {
        let Some(ting) = self.ting else { return Ok(()) };
        let cases: Vec<TestCase> = ids.iter().filter_map(|id| TestCase::parse(id, runner)).collect();
        let mut by_harness: BTreeMap<(&str, String), Vec<&TestCase>> = BTreeMap::new();
        for case in &cases {
            if let TestKind::Cargo { root, kind, target, .. } = &case.kind {
                if kind == "doc" { continue; }
                by_harness.entry((root.as_str(), format!("{kind}/{target}"))).or_default().push(case);
            }
        }
        let empty = BTreeSet::new();
        let mut pending = Vec::new();
        let mut names = BTreeSet::new();
        let mut roots = BTreeSet::new();
        let mut folders = BTreeSet::new();
        for ((root, harness), cases) in by_harness {
            let compiled = harnesses.get(&harness).unwrap_or(&empty);
            let sources: Vec<&String> = compiled.iter().filter(|f| f.ends_with(".rs")).collect();
            if let [only] = sources.as_slice() {
                for case in cases {
                    self.put(case, (*only).clone());
                }
                continue;
            }
            roots.insert(root);
            folders.insert(root.to_string());
            folders.extend(sources.into_iter().filter(|f| !path_within(root, f))
                .map(|file| file.rsplit_once('/').map_or("", |(dir, _)| dir).to_string()));
            let local: BTreeSet<_> = cases.iter().flat_map(|case| [segment(case, 1), segment(case, 2)]).flatten().collect();
            names.extend(local.iter().cloned());
            pending.push((cases, compiled, local));
        }
        if pending.is_empty() { return Ok(()); }
        let names: Vec<_> = names.into_iter().collect();
        let answer = ask_ting(ting, &names, &unders(folders), &roots, &self.ting_failed);
        for (cases, compiled, local) in pending {
            let Some((declared, raw)) = &answer else {
                for case in cases {
                    self.put(case, self.target_folder(case)?);
                }
                continue;
            };
            let ours = |paths: &Paths| -> Paths {
                local.iter().filter_map(|name| {
                    let files = paths.get(name)?.iter().filter(|p| p.ends_with(".rs") && compiled.contains(*p));
                    Some((name.clone(), files.cloned().collect()))
                }).collect()
            };
            let found = ours(declared);
            let shared = shared_names(&cases, &found);
            let written = ours(raw);
            for case in cases {
                let strict = segment(case, 1).is_some_and(|name| shared.contains(&name));
                self.put(case, self.resolve(case, strict, &found, &written, raw)?);
            }
        }
        Ok(())
    }

    fn put(&self, case: &TestCase, file: String) {
        self.placed.lock().unwrap_or_else(|e| e.into_inner()).insert(case.id.clone(), file);
    }
}

fn unders(folders: BTreeSet<String>) -> Vec<String> {
    let mut unders: Vec<String> = Vec::new();
    for folder in folders {
        if !unders.iter().any(|u| path_within(u, &folder)) {
            unders.push(folder);
        }
    }
    unders
}

#[cfg(test)]
#[path = "place_tests.rs"]
mod tests;
