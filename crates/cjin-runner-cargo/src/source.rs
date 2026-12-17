//! Where a libtest name is declared: Ting says (ruling 58), many tests to a question (ruling 70), without changing
//! the stored test identity; a test Ting cannot place belongs to its test target as a whole (ruling 81).
use super::Cargo;
use cjin_cases::{TestCase, TestKind};
use std::path::Path;

impl Cargo<'_> {
    /// The file `case` is written in. A doctest is written in the file rustdoc names it by (`src/lib.rs - item (line
    /// N)`, relative to its package or to the workspace) when that file is visible. A test this invocation listed is
    /// where Ting placed it, and a test of a stored listing where Ting placed it for that listing (`kept_place`). Any
    /// other (a stored id no listing names now, which may no longer exist) is followed from its target's root through
    /// the conventional module files that exist, an inline module staying in its parent, while each step leads to one
    /// file. A test none of these places (Ting could not, or a step leads to two files) belongs to its test target as a
    /// whole: its placement is the target's folder with a trailing `/` (`target_folder`). A program's test stored under
    /// its id from before k13 is placed as the program's test (`current`).
    pub fn test_file(&self, case: &TestCase) -> Result<String, String> {
        let TestKind::Cargo { root, kind, name, .. } = &case.kind else { return Ok(case.file()) };
        if kind == "doc" {
            let path = name.split(" - ").next().unwrap_or_default().replace('\\', "/");
            let named = [cjin_cases::path_join(root, &path), path].into_iter().find(|file| self.visible.contains(file));
            return Ok(named.unwrap_or_else(|| case.file()));
        }
        if let Some(file) = self.placement(root, &case.id)? {
            return Ok(file);
        }
        let case = &self.current(case)?;
        if let Some(file) = self.placement(root, &case.id)? {
            return Ok(file);
        }
        match self.guess(case)? {
            Some(file) => Ok(file),
            None => self.target_folder(case),
        }
    }

    /// Where Ting placed test `id` of package `root`: for this invocation's listing, or for a stored listing.
    fn placement(&self, root: &str, id: &str) -> Result<Option<String>, String> {
        if let Some(file) = self.placed.lock().unwrap_or_else(|e| e.into_inner()).get(id) {
            return Ok(Some(file.clone()));
        }
        self.kept_place(root, id)
    }

    /// The case `case` is now (the k13 review). Before k13 a program's own tests had a library's ids
    /// (`<root>/unit/<program>`, now `<root>/bin/<program>`): a `unit` test whose target Cargo names as one of its
    /// package's programs and as none of its libraries is that program's test. Any other case is itself, an old id of a
    /// library and program sharing a name too: it stays the library's, never guessed to be the program's.
    pub(super) fn current(&self, case: &TestCase) -> Result<TestCase, String> {
        let TestKind::Cargo { root, kind, target, name } = &case.kind else { return Ok(case.clone()) };
        if kind != "unit" {
            return Ok(case.clone());
        }
        let targets = self.package_targets(root)?;
        let kinds: Vec<&str> = targets.iter().filter(|t| t["name"] == *target).filter_map(super::build_cargo::harness_kind).collect();
        if kinds.contains(&"unit") || !kinds.contains(&"bin") {
            return Ok(case.clone());
        }
        let kind = TestKind::Cargo { root: root.clone(), kind: "bin".into(), target: target.clone(), name: name.clone() };
        Ok(TestCase { id: format!("{}:{root}/bin/{target}::{name}", case.runner), runner: case.runner.clone(), kind })
    }

    /// Whether `file` holds a Rust test module alone: named so (`cjin_cases::is_test_module_file`), or, whatever its
    /// name (a module mounted by `#[path]` or named as its author liked), compiled into a library's or a program's test
    /// harness but not into the library or program itself, as their dep-info said when this runner listed them or
    /// when the placements answering for their stored listing were made (ruling 77).
    pub fn is_test_module(&self, file: &str) -> bool {
        cjin_cases::is_test_module_file(file) || self.modules.lock().unwrap_or_else(|e| e.into_inner()).contains(file)
    }

    /// The placement of a test of `case`'s target that belongs to the target as a whole (ruling 81): the folder of the
    /// target's root source file with a trailing `/` (`crates/a/src/` for a library's own tests, `crates/a/tests/suite/`
    /// for `tests/suite/main.rs`); the package's `src/` or `tests/` when Cargo names no such target.
    pub(super) fn target_folder(&self, case: &TestCase) -> Result<String, String> {
        let TestKind::Cargo { root, kind, .. } = &case.kind else { return Ok(case.file()) };
        let folder = match self.target_source(case)? {
            Some(source) => source.rsplit_once('/').map_or(String::new(), |(dir, _)| dir.to_string()),
            None => cjin_cases::path_join(root, if kind == "test" { "tests" } else { "src" }),
        };
        Ok(format!("{folder}/"))
    }

    /// The source file Cargo names as the root of `case`'s target, relative to the top.
    pub(super) fn target_source(&self, case: &TestCase) -> Result<Option<String>, String> {
        let TestKind::Cargo { root, kind, target, .. } = &case.kind else { return Ok(None) };
        let top = self.ctx.evaluator.top();
        Ok(self.package_targets(root)?.iter()
            .find(|t| t["name"] == *target && super::build_cargo::harness_kind(t) == Some(kind.as_str()))
            .and_then(|t| t["src_path"].as_str()).and_then(|p| Path::new(p).strip_prefix(top).ok())
            .map(|p| p.to_string_lossy().replace('\\', "/")))
    }

    /// The targets Cargo names in package `root` (`cargo metadata`); none when it has no manifest.
    fn package_targets(&self, root: &str) -> Result<Vec<serde_json::Value>, String> {
        let manifest = self.ctx.evaluator.top().join(root).join("Cargo.toml");
        if !manifest.is_file() {
            return Ok(Vec::new());
        }
        let metadata = self.workspace_meta(root)?;
        Ok(metadata["packages"].as_array().into_iter().flatten()
            .find(|p| p["manifest_path"].as_str().map(Path::new) == Some(&manifest))
            .and_then(|p| p["targets"].as_array()).cloned().unwrap_or_default())
    }

    /// The file `case`'s module path leads to from its target's root, through the conventional module files that
    /// exist; an inline module stays in its parent. None when a step leads to two files (`m.rs` and `m/mod.rs`): the
    /// path is ambiguous, and no guess is made.
    pub(super) fn guess(&self, case: &TestCase) -> Result<Option<String>, String> {
        let TestKind::Cargo { name, .. } = &case.kind else { return Ok(Some(case.file())) };
        let Some(source) = self.target_source(case)? else { return Ok(Some(case.file())) };
        let mut file = source.clone();
        let mut dir = Path::new(&source).parent().unwrap_or(Path::new("")).to_owned();
        let mut parts = name.split("::").peekable();
        while let Some(part) = parts.next() {
            if parts.peek().is_none() { break; }
            dir.push(part);
            let found: Vec<String> = [dir.with_extension("rs"), dir.join("mod.rs")].iter()
                .map(|path| path.to_string_lossy().replace('\\', "/")).filter(|path| self.visible.contains(path)).collect();
            match found.as_slice() {
                [] => {}
                [one] => file = one.clone(),
                _ => return Ok(None),
            }
        }
        Ok(Some(file))
    }
}
