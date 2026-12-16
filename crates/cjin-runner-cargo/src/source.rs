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
        self.guess(case)
    }

    /// Places every test of `ids` (listed by `runner`) as Ting declares it, a question per hundred names: among the
    /// functions of its last name declared in its package, the one in the file its module path leads to; else the one
    /// in its target's folder; else the one whose path names most of its modules (then whose name shares most words
    /// with the module holding it). A test whose last name Ting places
    /// nowhere is looked for by the name of the module holding it (a test a macro made inside a module named after a
    /// function), then by the files its last name is written in at all (a test a macro made from a table of names),
    /// chosen the same way. Each test Ting cannot place, or places in several files alike, is said with why; the
    /// listing is then incomplete. Without Ting, nothing is placed.
    pub(super) fn place(&self, runner: &RunnerConfig, ids: &[String]) -> Result<Vec<String>, String> {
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
            let mut left: Vec<&TestCase> = cases;
            for depth in [1, 2] {
                let names: BTreeSet<String> = left.iter().filter_map(|case| segment(case, depth)).collect();
                let names: Vec<String> = names.into_iter().collect();
                let found = ting.declared_all(&names, root).map_err(|e| format!("Ting cannot say where the tests of {root} are declared: {e}"))?;
                let mut next = Vec::new();
                for case in left {
                    let files: BTreeSet<String> = segment(case, depth).and_then(|name| found.get(&name)).into_iter().flatten()
                        .filter(|d| d.path.ends_with(".rs") && path_within(root, &d.path)).map(|d| d.path.clone()).collect();
                    match self.choose(case, &files)? {
                        Some(file) => {
                            self.placed.lock().unwrap_or_else(|e| e.into_inner()).insert(case.id.clone(), file);
                        }
                        None if files.is_empty() => next.push(case),
                        None => {
                            let many: Vec<&str> = files.iter().map(String::as_str).collect();
                            unplaced.push(refusal(case, root, format!("Ting places it in {} files alike ({})", many.len(), many.join(", "))));
                        }
                    }
                }
                left = next;
            }
            let names: Vec<String> = left.iter().filter_map(|case| segment(case, 1)).collect::<BTreeSet<_>>().into_iter().collect();
            let written = if names.is_empty() { Default::default() } else {
                ting.mentioned_all(&names, root).map_err(|e| format!("Ting cannot say where the tests of {root} are written: {e}"))?
            };
            for case in left {
                let files: BTreeSet<String> = segment(case, 1).and_then(|name| written.get(&name)).into_iter().flatten()
                    .filter(|path| path.ends_with(".rs") && path_within(root, path)).cloned().collect();
                match self.choose(case, &files)? {
                    Some(file) => {
                        self.placed.lock().unwrap_or_else(|e| e.into_inner()).insert(case.id.clone(), file);
                    }
                    None if files.is_empty() => unplaced.push(refusal(case, root, "Ting places no declaration of it there, and has its name written nowhere there".into())),
                    None => {
                        let many: Vec<&str> = files.iter().map(String::as_str).collect();
                        unplaced.push(refusal(case, root, format!("Ting has its name written in {} files alike ({})", many.len(), many.join(", "))));
                    }
                }
            }
        }
        Ok(unplaced)
    }

    /// The one file of `files` (where Ting declares the test's name in its package) `case` is written in, if one can
    /// be told: the file its module path leads to, the only one, the only one in its target's folder, or the one
    /// whose path names most of its modules, then whose name shares most words with the module holding the test (a
    /// module kept by `#[path]` in a file of another name).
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
        let modules = &modules[..modules.len().saturating_sub(1)];
        let pool: Vec<&String> = if near.is_empty() { files.iter().collect() } else { near };
        let holder: BTreeSet<&str> = modules.last().map(|m| m.split('_').collect()).unwrap_or_default();
        let score = |file: &str| {
            let parts: BTreeSet<&str> = file.trim_end_matches(".rs").split('/').filter(|p| *p != "mod").collect();
            let named = modules.iter().filter(|m| parts.contains(*m)).count();
            let stem = file.trim_end_matches(".rs").trim_end_matches("/mod").rsplit('/').next().unwrap_or_default();
            (named, stem.split('_').filter(|w| holder.contains(w)).count())
        };
        let best = pool.iter().map(|f| score(f)).max().unwrap_or_default();
        let top: Vec<&&String> = pool.iter().filter(|f| score(f) == best).collect();
        Ok((top.len() == 1).then(|| (*top[0]).clone()))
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
