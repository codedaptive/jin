use super::ask_ting::ask_ting;
use super::place_names::{segment, shared_names};
use super::Cargo;
use cjin_cases::{path_within, RunnerConfig, TestCase, TestKind};
use std::collections::{BTreeMap, BTreeSet};

type Paths = BTreeMap<String, Vec<String>>;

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
        for ((root, harness), cases) in by_harness {
            let compiled = harnesses.get(&harness).unwrap_or(&empty);
            let sources: Vec<&String> = compiled.iter().filter(|f| f.ends_with(".rs")).collect();
            if let [only] = sources.as_slice() {
                for case in cases {
                    self.put(case, (*only).clone());
                }
                continue;
            }
            let names: Vec<String> = cases.iter().flat_map(|case| [segment(case, 1), segment(case, 2)]).flatten()
                .collect::<BTreeSet<_>>().into_iter().collect();
            let Some((mut found, raw)) = ask_ting(ting, &names, &unders(root, sources), root, &self.ting_failed) else {
                for case in cases {
                    self.put(case, self.target_folder(case)?);
                }
                continue;
            };
            let ours = |path: &String| compiled.contains(path) && path.ends_with(".rs");
            for paths in found.values_mut() { paths.retain(ours); }
            let shared = shared_names(&cases, &found);
            let written: Paths = raw.iter().map(|(name, paths)| {
                (name.clone(), paths.iter().filter(|p| ours(p)).cloned().collect())
            }).collect();
            for case in cases {
                let strict = segment(case, 1).is_some_and(|name| shared.contains(&name));
                self.put(case, self.resolve(case, strict, &found, &written, &raw)?);
            }
        }
        Ok(())
    }

    fn resolve(&self, case: &TestCase, strict: bool, found: &Paths, written: &Paths, raw: &Paths) -> Result<String, String> {
        let at = |paths: &Paths, depth| -> BTreeSet<String> {
            segment(case, depth).and_then(|name| paths.get(&name)).into_iter().flatten().cloned().collect()
        };
        for depth in [1, 2] {
            if let Some(file) = self.choose(case, &at(found, depth), strict)? { return Ok(file); }
        }
        let holder = at(written, 2);
        let guess = self.guess(case)?;
        if let Some(file) = guess.as_ref().filter(|g| holder.len() == 1 && holder.contains(*g)) {
            return Ok(file.clone());
        }
        let files = at(written, 1);
        if let Some(file) = self.choose(case, &files, strict)? { return Ok(file); }
        if let Some(file) = guess.filter(|g| files.len() > 1 && !files.contains(g)) {
            let named = segment(case, 1).and_then(|name| raw.get(&name));
            if named.is_some_and(|paths| paths.contains(&file)) { return Ok(file); }
        }
        self.target_folder(case)
    }

    fn put(&self, case: &TestCase, file: String) {
        self.placed.lock().unwrap_or_else(|e| e.into_inner()).insert(case.id.clone(), file);
    }
}

fn unders(root: &str, sources: Vec<&String>) -> Vec<String> {
    let mut unders = vec![root.to_string()];
    for file in sources.into_iter().filter(|f| !path_within(root, f)) {
        let folder = file.rsplit_once('/').map_or("", |(dir, _)| dir).to_string();
        if !unders.iter().any(|u| path_within(u, &folder)) {
            unders.retain(|u| !path_within(&folder, u) || u == root);
            unders.push(folder);
        }
    }
    unders
}

#[cfg(test)]
#[path = "place_tests.rs"]
mod tests;
