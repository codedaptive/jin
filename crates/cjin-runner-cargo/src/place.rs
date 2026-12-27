use super::ask_ting::ask_ting;
use super::place_names::{segment, shared_names};
use super::Cargo;
use cjin_cases::{path_within, RunnerConfig, TestCase, TestKind};
use std::collections::{BTreeMap, BTreeSet};

impl Cargo<'_> {
    pub(super) fn place(&self, runner: &RunnerConfig, ids: &[String], harnesses: &BTreeMap<String, BTreeSet<String>>) -> Result<(), cjin_runner::StepFault> {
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
            let mut unders: Vec<String> = vec![root.to_string()];
            for file in sources.iter().filter(|f| !path_within(root, f)) {
                let folder = file.rsplit_once('/').map_or("", |(dir, _)| dir).to_string();
                if !unders.iter().any(|u| path_within(u, &folder)) {
                    unders.retain(|u| !path_within(&folder, u) || u == root);
                    unders.push(folder);
                }
            }
            let ours = |path: &str| compiled.contains(path) && path.ends_with(".rs");
            let left_out = |folder: &str| cjin_runner::left_out_folder(folder, &self.left_out, self.ctx.tracked);
            let ask = |names: &[String], declares: bool| ask_ting(ting, names, declares, &unders, ours, left_out, &self.ting_failed);
            let mut shared = BTreeSet::new();
            let mut cut: [BTreeSet<String>; 2] = Default::default();
            let mut several: BTreeSet<&str> = BTreeSet::new();
            let strict = |case: &TestCase, shared: &BTreeSet<String>| segment(case, 1).is_some_and(|name| shared.contains(&name));
            let mut left: Vec<&TestCase> = cases;
            for depth in [1, 2] {
                let names: Vec<String> = left.iter().filter_map(|case| segment(case, depth)).collect::<BTreeSet<_>>().into_iter().collect();
                let Some((found, cuts)) = ask(&names, true) else { break };
                cut[depth - 1].extend(cuts);
                left = self.put_cut(left, &cut, &several)?;
                if depth == 1 {
                    shared = shared_names(&left, &found);
                }
                let mut next = Vec::new();
                for case in left {
                    let files: BTreeSet<String> = segment(case, depth).and_then(|name| found.get(&name)).into_iter().flatten().cloned().collect();
                    if depth == 1 && files.len() > 1 {
                        several.insert(case.id.as_str());
                    }
                    match self.choose(case, &files, strict(case, &shared))? {
                        Some(file) => self.put(case, file),
                        None => next.push(case),
                    }
                }
                left = next;
            }
            let names: Vec<String> = left.iter().flat_map(|case| [segment(case, 2), segment(case, 1)]).flatten()
                .collect::<BTreeSet<_>>().into_iter().collect();
            let written = if names.is_empty() { Some(Default::default()) } else { ask(&names, false) };
            let Some((written, cuts)) = written else {
                for case in left {
                    self.put(case, self.target_folder(case)?);
                }
                continue;
            };
            for at_depth in &mut cut {
                at_depth.extend(cuts.iter().cloned());
            }
            several.extend(left.iter().copied().filter(|case| {
                segment(case, 1).and_then(|name| written.get(&name)).is_some_and(|at| at.iter().collect::<BTreeSet<_>>().len() > 1)
            }).map(|case| case.id.as_str()));
            left = self.put_cut(left, &cut, &several)?;
            let mut doubtful: BTreeMap<String, Vec<&TestCase>> = BTreeMap::new();
            for case in left {
                let at = |depth: usize| -> BTreeSet<String> {
                    segment(case, depth).and_then(|name| written.get(&name)).into_iter().flatten().cloned().collect()
                };
                let holder = at(2);
                let guess = self.guess(case)?;
                if let Some(guess) = guess.clone().filter(|g| holder.len() == 1 && holder.contains(g)) {
                    self.put(case, guess);
                    continue;
                }
                let files = at(1);
                match (self.choose(case, &files, strict(case, &shared))?, guess) {
                    (Some(file), _) => self.put(case, file),
                    (None, Some(guess)) if files.len() > 1 && !files.contains(&guess) => doubtful.entry(guess).or_default().push(case),
                    (None, _) => self.put(case, self.target_folder(case)?),
                }
            }
            for (guess, cases) in doubtful {
                let names: Vec<String> = cases.iter().filter_map(|case| segment(case, 1)).collect::<BTreeSet<_>>().into_iter().collect();
                let there = if self.ting_failed.get().is_some() { None } else {
                    match ting.mentioned_all(&names, &guess, cjin_runner::ting_wait_end(None))
                        .and_then(|found| cjin_runner::ting_failed_name(&found).map_or(Ok(found), Err)) {
                        Ok(found) => Some(found),
                        Err(error) if cjin_runner::ting_passed_over(&error, left_out) => None,
                        Err(error) => {
                            let _ = self.ting_failed.set(error);
                            None
                        }
                    }
                };
                for case in cases {
                    let named = there.as_ref().zip(segment(case, 1)).and_then(|(there, name)| there.get(&name)).and_then(|at| at.as_ref().ok());
                    if named.is_some_and(|at| at.iter().any(|p| p == &guess)) {
                        self.put(case, guess.clone());
                    } else {
                        self.put(case, self.target_folder(case)?);
                    }
                }
            }
        }
        Ok(())
    }

    fn put(&self, case: &TestCase, file: String) {
        self.placed.lock().unwrap_or_else(|e| e.into_inner()).insert(case.id.clone(), file);
    }

    fn put_cut<'c>(&self, left: Vec<&'c TestCase>, cut: &[BTreeSet<String>; 2], several: &BTreeSet<&str>) -> Result<Vec<&'c TestCase>, cjin_runner::StepFault> {
        let (gone, kept): (Vec<_>, Vec<_>) = left.into_iter().partition(|case| {
            let cut_at = |depth: usize| segment(case, depth).is_some_and(|name| cut[depth - 1].contains(&name));
            cut_at(1) || (several.contains(case.id.as_str()) && cut_at(2))
        });
        for case in gone {
            self.put(case, self.target_folder(case)?);
        }
        Ok(kept)
    }
}

#[cfg(test)]
#[path = "place_tests.rs"]
mod tests;
