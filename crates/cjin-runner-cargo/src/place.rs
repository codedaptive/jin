use super::ask_ting::ask_ting;
use super::place_names::{segment, shared_names};
use super::Cargo;
use cjin_cases::{path_within, RunnerConfig, TestCase, TestKind};
use cjin_runner::split_cut_short;
use cjin_ting::Ting;
use std::collections::{BTreeMap, BTreeSet};

type Answers = BTreeMap<String, Vec<String>>;
type Names = BTreeSet<String>;

fn cut_short(case: &TestCase, cut: &Names) -> bool {
    [1, 2].into_iter().filter_map(|depth| segment(case, depth)).any(|name| cut.contains(&name))
}

fn unders(root: &str, sources: &[&String]) -> Vec<String> {
    let mut unders = vec![root.to_string()];
    for file in sources.iter().filter(|f| !path_within(root, f)) {
        let folder = file.rsplit_once('/').map_or("", |(dir, _)| dir).to_string();
        if !unders.iter().any(|u| path_within(u, &folder)) {
            unders.retain(|u| !path_within(&folder, u) || u == root);
            unders.push(folder);
        }
    }
    unders
}

impl Cargo<'_> {
    pub(super) fn place(&self, runner: &RunnerConfig, ids: &[String], harnesses: &BTreeMap<String, BTreeSet<String>>) -> Result<(), String> {
        let Some(ting) = self.ting else { return Ok(()) };
        let cases: Vec<TestCase> = ids.iter().filter_map(|id| TestCase::parse(id, runner))
            .filter(|case| matches!(&case.kind, TestKind::Cargo { kind, .. } if kind != "doc")).collect();
        let mut by_harness: BTreeMap<(&str, String), Vec<&TestCase>> = BTreeMap::new();
        for case in &cases {
            if let TestKind::Cargo { root, kind, target, .. } = &case.kind {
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
            let folders = unders(root, &sources);
            let ours = |path: &str| compiled.contains(path) && path.ends_with(".rs");
            self.place_harness(ting, cases, |names, declares| ask_ting(ting, names, declares, &folders, root, ours, &self.ting_failed))?;
        }
        Ok(())
    }

    fn place_harness(&self, ting: &dyn Ting, mut left: Vec<&TestCase>, ask: impl Fn(&[String], bool) -> Option<(Answers, Names)>) -> Result<(), String> {
        let mut shared = Names::new();
        let mut cut = Names::new();
        for depth in [1, 2] {
            let names: Vec<String> = left.iter().filter_map(|case| segment(case, depth)).collect::<Names>().into_iter().collect();
            let Some((found, missing)) = ask(&names, true) else { break };
            cut.extend(missing);
            if depth == 1 {
                shared = shared_names(&left, &found);
            }
            left = self.place_declared(left, depth, &found, &shared, &cut)?;
        }
        let names: Vec<String> = left.iter().flat_map(|case| [segment(case, 2), segment(case, 1)]).flatten()
            .collect::<Names>().into_iter().collect();
        let (written, missing) = if names.is_empty() { Default::default() } else { ask(&names, false).unwrap_or_default() };
        cut.extend(missing);
        let mut doubtful: BTreeMap<String, Vec<&TestCase>> = BTreeMap::new();
        for case in left {
            if cut_short(case, &cut) || written.is_empty() {
                self.put(case, self.target_folder(case)?);
                continue;
            }
            if let Some(guess) = self.place_written(case, &written, &shared)? {
                doubtful.entry(guess).or_default().push(case);
            }
        }
        self.place_doubtful(ting, doubtful, cut)
    }

    fn place_declared<'a>(&self, cases: Vec<&'a TestCase>, depth: usize, found: &Answers, shared: &Names, cut: &Names) -> Result<Vec<&'a TestCase>, String> {
        let mut left = Vec::new();
        for case in cases {
            if cut_short(case, cut) {
                self.put(case, self.target_folder(case)?);
                continue;
            }
            let files = segment(case, depth).and_then(|name| found.get(&name)).into_iter().flatten().cloned().collect();
            let strict = segment(case, 1).is_some_and(|name| shared.contains(&name));
            match self.choose(case, &files, strict)? {
                Some(file) => self.put(case, file),
                None => left.push(case),
            }
        }
        Ok(left)
    }

    fn place_written(&self, case: &TestCase, written: &Answers, shared: &Names) -> Result<Option<String>, String> {
        let at = |depth| segment(case, depth).and_then(|name| written.get(&name)).into_iter().flatten().cloned().collect::<Names>();
        let holder = at(2);
        let guess = self.guess(case)?;
        if let Some(guess) = guess.clone().filter(|g| holder.len() == 1 && holder.contains(g)) {
            self.put(case, guess);
            return Ok(None);
        }
        let files = at(1);
        let strict = segment(case, 1).is_some_and(|name| shared.contains(&name));
        match (self.choose(case, &files, strict)?, guess) {
            (Some(file), _) => self.put(case, file),
            (None, Some(guess)) if files.len() > 1 && !files.contains(&guess) => return Ok(Some(guess)),
            (None, _) => self.put(case, self.target_folder(case)?),
        }
        Ok(None)
    }

    fn place_doubtful(&self, ting: &dyn Ting, doubtful: BTreeMap<String, Vec<&TestCase>>, mut cut: Names) -> Result<(), String> {
        for (guess, cases) in doubtful {
            let names: Vec<String> = cases.iter().filter_map(|case| segment(case, 1)).collect::<Names>().into_iter().collect();
            let mut there = Answers::new();
            if self.ting_failed.get().is_none() {
                match split_cut_short(&names, &mut |batch| ting.mentioned_all(batch, &guess)) {
                    Ok((found, missing)) => { there = found; cut.extend(missing); }
                    Err(e) => { let _ = self.ting_failed.set(e); }
                }
            }
            for case in cases {
                let named = segment(case, 1).and_then(|name| there.get(&name));
                if !cut_short(case, &cut) && named.is_some_and(|at| at.contains(&guess)) {
                    self.put(case, guess.clone());
                } else {
                    self.put(case, self.target_folder(case)?);
                }
            }
        }
        Ok(())
    }

    fn put(&self, case: &TestCase, file: String) {
        self.placed.lock().unwrap_or_else(|e| e.into_inner()).insert(case.id.clone(), file);
    }
}

#[cfg(test)]
#[path = "place_tests.rs"]
mod tests;
