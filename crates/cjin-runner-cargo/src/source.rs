//! Where a libtest name is declared: Ting says (ruling 58), many tests to a question (ruling 70), without changing
//! the stored test identity.
use super::Cargo;
use cjin_cases::{path_within, RunnerConfig, TestCase, TestKind};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

impl Cargo<'_> {
    /// The file `case` is written in. A doctest is written in the file rustdoc names it by (`src/lib.rs - item (line
    /// N)`, relative to its package or to the workspace) when that file is visible. A test this invocation listed is
    /// where Ting placed it. Any other (a stored id no listing names now, which may no longer exist) is followed from
    /// its target's root through the conventional module files that exist, an inline module staying in its parent.
    pub fn test_file(&self, case: &TestCase) -> Result<String, String> {
        let TestKind::Cargo { root, kind, name, .. } = &case.kind else { return Ok(case.file()) };
        if kind == "doc" {
            let path = name.split(" - ").next().unwrap_or_default().replace('\\', "/");
            let named = [cjin_cases::path_join(root, &path), path].into_iter().find(|file| self.visible.contains(file));
            return Ok(named.unwrap_or_else(|| case.file()));
        }
        if let Some(file) = self.placed.lock().unwrap_or_else(|e| e.into_inner()).get(&case.id) {
            return Ok(file.clone());
        }
        if let Some(file) = self.kept_place(root, &case.id)? {
            return Ok(file);
        }
        self.guess(case)
    }

    /// The store's unit under which the placements of the tests of package `root` are kept.
    fn placements_unit(root: &str) -> String {
        format!("placed:{root}")
    }

    /// Keeps where Ting placed each listed test of package `root`, so a later invocation answered by the stored
    /// listing places them the same way, never by a guess from the module path.
    pub(super) fn keep_places(&self, root: &str, ids: &[String]) -> Result<(), String> {
        let Some(store) = self.reads else { return Ok(()) };
        let placed = self.placed.lock().unwrap_or_else(|e| e.into_inner());
        let rows: Vec<cjin_rows::Row> = ids.iter().filter_map(|id| placed.get(id).map(|file| cjin_rows::Row::new("place", id, file))).collect();
        drop(placed);
        store.save_build_reads(&Self::placements_unit(root), "latest", &rows)
    }

    /// Where the newest listing of package `root` had Ting place test `id`, when it was kept and the file is still
    /// visible; every placement of that package is loaded at once.
    fn kept_place(&self, root: &str, id: &str) -> Result<Option<String>, String> {
        let Some(store) = self.reads else { return Ok(None) };
        let mut loaded = self.places_loaded.lock().unwrap_or_else(|e| e.into_inner());
        if loaded.insert(root.to_string()) {
            let rows = store.build_reads(&Self::placements_unit(root), "latest")?.unwrap_or_default();
            let mut placed = self.placed.lock().unwrap_or_else(|e| e.into_inner());
            for row in rows.into_iter().filter(|r| r.kind == "place" && self.visible.contains(&r.hash)) {
                placed.entry(row.name).or_insert(row.hash);
            }
        }
        drop(loaded);
        Ok(self.placed.lock().unwrap_or_else(|e| e.into_inner()).get(id).cloned())
    }

    /// Places every test of `ids` (listed by `runner`) as Ting declares it, a question per hundred names: among the
    /// functions of its last name declared in its package (its folder, and the files outside it its harnesses were
    /// compiled from, `compiled`), the one `choose` tells. A test whose last name Ting places
    /// nowhere is looked for by the name of the module holding it (a test a macro made inside a module named after a
    /// function), then, when Ting places it nowhere or in several files alike, by where names are written: the file
    /// its module path leads to when that file is the one file the name of the module holding it is written in (a
    /// module of tests a macro made), else the files its last name is written in at all, chosen the same way; a name
    /// written in many files is then asked of the file its module path leads to alone (a test a macro made from a
    /// table of names there). Each test Ting cannot place, or places in several files alike, is said with why; the
    /// listing is then incomplete. Without Ting, nothing is placed.
    pub(super) fn place(&self, runner: &RunnerConfig, ids: &[String], compiled: &BTreeSet<String>) -> Result<Vec<String>, String> {
        let Some(ting) = self.ting else { return Ok(Vec::new()) };
        let cases: Vec<TestCase> = ids.iter().filter_map(|id| TestCase::parse(id, runner))
            .filter(|case| matches!(&case.kind, TestKind::Cargo { kind, .. } if kind != "doc")).collect();
        let mut by_root: BTreeMap<&str, Vec<&TestCase>> = BTreeMap::new();
        for case in &cases {
            if let TestKind::Cargo { root, .. } = &case.kind {
                by_root.entry(root.as_str()).or_default().push(case);
            }
        }
        let mut unplaced = Vec::new();
        for (root, cases) in by_root {
            let mut unders: Vec<String> = vec![root.to_string()];
            for file in compiled.iter().filter(|f| f.ends_with(".rs") && !path_within(root, f)) {
                let folder = file.rsplit_once('/').map_or("", |(dir, _)| dir).to_string();
                if !unders.iter().any(|u| path_within(u, &folder)) {
                    unders.retain(|u| !path_within(&folder, u) || u == root);
                    unders.push(folder);
                }
            }
            let ours = |path: &str| path.ends_with(".rs") && (path_within(root, path) || compiled.contains(path));
            let ask = |names: &[String], declares: bool| -> Result<BTreeMap<String, Vec<String>>, String> {
                let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
                for under in &unders {
                    let outside = |e: &cjin_ting::TingError| under != root && e.to_string().contains("nothing indexed under");
                    let found: BTreeMap<String, Vec<String>> = if declares {
                        match ting.declared_all(names, under) {
                            Ok(found) => found.into_iter().map(|(name, at)| (name, at.into_iter().map(|d| d.path).collect())).collect(),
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
            let mut left: Vec<&TestCase> = cases;
            let mut alike: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
            for depth in [1, 2] {
                let names: BTreeSet<String> = left.iter().filter_map(|case| segment(case, depth)).collect();
                let names: Vec<String> = names.into_iter().collect();
                let found = ask(&names, true)?;
                let mut next = Vec::new();
                for case in left {
                    let files: BTreeSet<String> = segment(case, depth).and_then(|name| found.get(&name)).into_iter().flatten().cloned().collect();
                    match self.choose(case, &files)? {
                        Some(file) => {
                            self.placed.lock().unwrap_or_else(|e| e.into_inner()).insert(case.id.clone(), file);
                        }
                        None => {
                            if !files.is_empty() {
                                alike.entry(case.id.clone()).or_insert(files);
                            }
                            next.push(case);
                        }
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
                if holder.len() == 1 && holder.contains(&guess) {
                    self.placed.lock().unwrap_or_else(|e| e.into_inner()).insert(case.id.clone(), guess);
                    continue;
                }
                let files = at(1);
                match self.choose(case, &files)? {
                    Some(file) => {
                        self.placed.lock().unwrap_or_else(|e| e.into_inner()).insert(case.id.clone(), file);
                    }
                    None if files.len() > 1 && !files.contains(&guess) => doubtful.entry(guess).or_default().push(case),
                    None => {
                        let why = match alike.get(&case.id) {
                            Some(declared) => format!("Ting places it in {} files alike ({})", declared.len(),
                                declared.iter().map(String::as_str).collect::<Vec<_>>().join(", ")),
                            None if files.is_empty() => "Ting places no declaration of it there, and has its name written nowhere there".into(),
                            None => format!("Ting has its name written in {} files alike ({})", files.len(),
                                files.iter().map(String::as_str).collect::<Vec<_>>().join(", ")),
                        };
                        unplaced.push(refusal(case, root, why));
                    }
                }
            }
            for (guess, cases) in doubtful {
                let names: Vec<String> = cases.iter().filter_map(|case| segment(case, 1)).collect::<BTreeSet<_>>().into_iter().collect();
                let there = ting.mentioned_all(&names, &guess).map_err(|e| format!("Ting cannot say where the tests of {root} are written: {e}"))?;
                for case in cases {
                    if segment(case, 1).and_then(|name| there.get(&name)).is_some_and(|at| at.iter().any(|p| p == &guess)) {
                        self.placed.lock().unwrap_or_else(|e| e.into_inner()).insert(case.id.clone(), guess.clone());
                    } else {
                        let why = format!("Ting has its name written in many files, and not in {guess}, where its module path leads");
                        unplaced.push(refusal(case, root, why));
                    }
                }
            }
        }
        Ok(unplaced)
    }

    /// The one file of `files` (where Ting declares the test's name in its package) `case` is written in, if one can
    /// be told: the file its module path leads to, the only one, the only one in its target's folder, or the only one
    /// named after the module holding the test (a module kept by `#[path]` in a file of its own name); otherwise none,
    /// and the test is refused as placed in several files alike.
    fn choose(&self, case: &TestCase, files: &BTreeSet<String>) -> Result<Option<String>, String> {
        if files.len() <= 1 {
            return Ok(files.iter().next().cloned());
        }
        let guess = self.guess(case)?;
        if files.contains(&guess) {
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

    /// The source file Cargo names as the root of `case`'s target, relative to the top.
    fn target_source(&self, case: &TestCase) -> Result<Option<String>, String> {
        let TestKind::Cargo { root, kind, target, .. } = &case.kind else { return Ok(None) };
        let top = self.ctx.evaluator.top();
        let manifest = top.join(root).join("Cargo.toml");
        if !manifest.is_file() {
            return Ok(None);
        }
        let metadata = self.workspace_meta(root)?;
        Ok(metadata["packages"].as_array().into_iter().flatten()
            .find(|p| p["manifest_path"].as_str().map(Path::new) == Some(&manifest))
            .and_then(|p| p["targets"].as_array()).into_iter().flatten()
            .find(|t| t["name"] == *target && (t["kind"][0] == "test") == (kind == "test"))
            .and_then(|t| t["src_path"].as_str()).and_then(|p| Path::new(p).strip_prefix(top).ok())
            .map(|p| p.to_string_lossy().replace('\\', "/")))
    }

    /// The file `case`'s module path leads to from its target's root, through the conventional module files that
    /// exist; an inline module stays in its parent.
    fn guess(&self, case: &TestCase) -> Result<String, String> {
        let TestKind::Cargo { name, .. } = &case.kind else { return Ok(case.file()) };
        let Some(source) = self.target_source(case)? else { return Ok(case.file()) };
        let mut file = source.clone();
        let mut dir = Path::new(&source).parent().unwrap_or(Path::new("")).to_owned();
        let mut parts = name.split("::").peekable();
        while let Some(part) = parts.next() {
            if parts.peek().is_none() { break; }
            dir.push(part);
            for path in [dir.with_extension("rs"), dir.join("mod.rs")] {
                let candidate = path.to_string_lossy().replace('\\', "/");
                if self.visible.contains(&candidate) {
                    file = candidate;
                    break;
                }
            }
        }
        Ok(file)
    }
}

/// The `depth`th name of `case`'s path from its end (1: the test's own name; 2: the module holding it), if any.
fn segment(case: &TestCase, depth: usize) -> Option<String> {
    let TestKind::Cargo { name, .. } = &case.kind else { return None };
    let parts: Vec<&str> = name.split("::").collect();
    parts.len().checked_sub(depth).map(|at| parts[at].to_string())
}

/// Why `case` of package `root` could not be placed, and the fix.
fn refusal(case: &TestCase, root: &str, why: String) -> String {
    format!(
        "{}: {why}; Jin asks Ting where a test is declared and does not read source code to find it (ruling 58), so the \
         listing of {root} is incomplete. Run ccting sync, then prove again.", case.id
    )
}
