//! Placing each listed test where Ting declares it (ruling 58), many tests to a question (ruling 70); a test Ting
//! cannot place belongs to its test target as a whole (ruling 81).
use super::place_names::{is_method, segment, shared_names};
use super::Cargo;
use cjin_cases::{path_within, RunnerConfig, TestCase, TestKind};
use std::collections::{BTreeMap, BTreeSet};

impl Cargo<'_> {
    /// Places every test of `ids` (listed by `runner`) as Ting declares it, a question per hundred names, among the
    /// files its own harness was compiled from (`harnesses`, by `<kind>/<target>`: a test is written in no other file,
    /// so a function of the same name in a file the harness does not compile, the package's library for a `tests/`
    /// target, never places it). Only a free function can be a test, so a method Ting names (`Owner::name`) never
    /// places one. A harness compiled from one file holds its tests there. Otherwise a test goes to the one function of
    /// its last name `choose` tells; when Ting places that name nowhere, it is looked for by the name of the module
    /// holding it (a test a macro made inside a module named after a function), then, when Ting places it nowhere or
    /// in several files alike, by where names are written: the file its module path leads to when that file is the one
    /// file the name of the module holding it is written in (a module of tests a macro made), else the files its last
    /// name is written in at all, chosen the same way; a name written in many files is then asked of the file its
    /// module path leads to alone (a test a macro made from a table of names there). A test whose name more than one
    /// function of its harness bears (`shared_names`: another of its tests, or declarations in two of its files) is
    /// never placed by the name: only in the file its module path leads to (`guess`) among those found, at every step
    /// (the k13 review). A test still unplaced (no
    /// declaration, or several files alike) belongs to its test target as a whole (`target_folder`, ending in `/`); the
    /// listing goes on. Without Ting, nothing is placed. An error is Ting's failure to answer.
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
            let mut unders: Vec<String> = vec![root.to_string()];
            for file in sources.iter().filter(|f| !path_within(root, f)) {
                let folder = file.rsplit_once('/').map_or("", |(dir, _)| dir).to_string();
                if !unders.iter().any(|u| path_within(u, &folder)) {
                    unders.retain(|u| !path_within(&folder, u) || u == root);
                    unders.push(folder);
                }
            }
            let ours = |path: &str| compiled.contains(path) && path.ends_with(".rs");
            let ask = |names: &[String], declares: bool| -> Result<BTreeMap<String, Vec<String>>, String> {
                let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
                for under in &unders {
                    let outside = |e: &cjin_ting::TingError| under != root && e.to_string().contains("nothing indexed under");
                    let found: BTreeMap<String, Vec<String>> = if declares {
                        match ting.declared_all(names, under) {
                            Ok(found) => found.into_iter().map(|(name, at)| {
                                (name, at.into_iter().filter(|d| !is_method(&d.qualified)).map(|d| d.path).collect())
                            }).collect(),
                            Err(e) if outside(&e) => continue,
                            Err(e) => return Err(format!("Ting cannot say where the tests of {root} are declared: {e}")),
                        }
                    } else {
                        match ting.mentioned_all(names, under) {
                            Ok(found) => found,
                            Err(e) if outside(&e) => continue,
                            Err(e) => return Err(format!("Ting cannot say where the tests of {root} are written: {e}")),
                        }
                    };
                    for (name, paths) in found {
                        out.entry(name).or_default().extend(paths.into_iter().filter(|p| ours(p)));
                    }
                }
                Ok(out)
            };
            let mut shared = BTreeSet::new();
            let strict = |case: &TestCase, shared: &BTreeSet<String>| segment(case, 1).is_some_and(|name| shared.contains(&name));
            let mut left: Vec<&TestCase> = cases;
            for depth in [1, 2] {
                let names: Vec<String> = left.iter().filter_map(|case| segment(case, depth)).collect::<BTreeSet<_>>().into_iter().collect();
                let found = ask(&names, true)?;
                if depth == 1 {
                    shared = shared_names(&left, &found);
                }
                let mut next = Vec::new();
                for case in left {
                    let files: BTreeSet<String> = segment(case, depth).and_then(|name| found.get(&name)).into_iter().flatten().cloned().collect();
                    match self.choose(case, &files, strict(case, &shared))? {
                        Some(file) => self.put(case, file),
                        None => next.push(case),
                    }
                }
                left = next;
            }
            let names: Vec<String> = left.iter().flat_map(|case| [segment(case, 2), segment(case, 1)]).flatten()
                .collect::<BTreeSet<_>>().into_iter().collect();
            let written = if names.is_empty() { Default::default() } else { ask(&names, false)? };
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
                let there = ting.mentioned_all(&names, &guess).map_err(|e| format!("Ting cannot say where the tests of {root} are written: {e}"))?;
                for case in cases {
                    if segment(case, 1).and_then(|name| there.get(&name)).is_some_and(|at| at.iter().any(|p| p == &guess)) {
                        self.put(case, guess.clone());
                    } else {
                        self.put(case, self.target_folder(case)?);
                    }
                }
            }
        }
        Ok(())
    }

    /// Records that `case` is written in `file` (or belongs to the target whose folder `file` is).
    fn put(&self, case: &TestCase, file: String) {
        self.placed.lock().unwrap_or_else(|e| e.into_inner()).insert(case.id.clone(), file);
    }

    /// The one file of `files` (where Ting declares the test's name among the files its harness was compiled from)
    /// `case` is written in, if one can be told: the only one, the file its module path leads to when that path is
    /// not ambiguous, the only one in its target's folder, or the only one named after the module holding the test (a
    /// module kept by `#[path]` in a file of its own name); otherwise none. With `strict` (the test's name is shared in
    /// its harness, `shared_names`), only the file its module path leads to, never one told by the name alone.
    fn choose(&self, case: &TestCase, files: &BTreeSet<String>, strict: bool) -> Result<Option<String>, String> {
        if strict {
            return Ok(self.guess(case)?.filter(|guess| files.contains(guess)));
        }
        if files.len() <= 1 {
            return Ok(files.iter().next().cloned());
        }
        if let Some(guess) = self.guess(case)?.filter(|g| files.contains(g)) {
            return Ok(Some(guess));
        }
        let folder = self.target_source(case)?.and_then(|s| s.rsplit_once('/').map(|(dir, _)| dir.to_string()));
        let near: Vec<&String> = files.iter().filter(|f| folder.as_ref().is_some_and(|dir| path_within(dir, f))).collect();
        if near.len() == 1 {
            return Ok(Some(near[0].clone()));
        }
        let TestKind::Cargo { name, .. } = &case.kind else { return Ok(None) };
        let modules: Vec<&str> = name.split("::").collect();
        let Some(holder) = modules.len().checked_sub(2).map(|at| modules[at]) else { return Ok(None) };
        let pool: Vec<&String> = if near.is_empty() { files.iter().collect() } else { near };
        let stem = |file: &str| file.trim_end_matches(".rs").trim_end_matches("/mod").rsplit('/').next().unwrap_or_default().to_string();
        let named: Vec<&&String> = pool.iter().filter(|f| stem(f) == holder).collect();
        Ok((named.len() == 1).then(|| (*named[0]).clone()))
    }
}
