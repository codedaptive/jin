//! A declared test file in which the runner lists no test (ruling 45).
use crate::prove::Run;
use crate::scope::within;
use cjin_rows::ABSENT;
use std::collections::BTreeSet;

impl Run<'_> {
    /// One line per new or changed declared test file in scope that a runner root holding it listed, and in which no
    /// root lists a test: the file, its level, the listings, and the usual causes. Empty when there is none. A file
    /// no root holding it was listed for, or one a root holding it failed to list, is not judged here.
    pub(crate) fn empty_declared(&self) -> Vec<String> {
        let changed: BTreeSet<&String> = self.scope.changed.values().flat_map(|c| c.files.iter()).collect();
        let listed: BTreeSet<&str> = self.listed.values().flatten().map(|l| l.file.as_str()).collect();
        let mut lines = Vec::new();
        for file in changed {
            let Some(level) = self.scope.declared.get(file) else { continue };
            if self.scope.states.file(file) == ABSENT || listed.contains(file.as_str()) {
                continue;
            }
            let holding: Vec<String> = self.world.config.runners.iter()
                .flat_map(|runner| runner.roots.iter().map(move |root| (runner, root)))
                .filter(|(_, root)| within(std::slice::from_ref(&root.path), file))
                .map(|(runner, root)| format!("{}:{}", runner.name, root.path))
                .collect();
            let sources: Vec<String> = holding.iter().filter(|source| self.listed.contains_key(*source)).cloned().collect();
            if sources.is_empty() || holding.iter().any(|source| self.failed.contains(source)) {
                continue;
            }
            lines.push(format!(
                "{file} declares level {level}, but the runner lists no test in it (listed: {}). Usual causes: it is not wired \
                 into the build (Rust: a file under src/ or in a folder under tests/ needs a `mod` line in the module above it), \
                 the runner's collector does not match it (pytest collects test_*.py and *_test.py), or every test in it is \
                 ignored. Give it a test the runner lists, or delete the file.",
                sources.join(", ")
            ));
        }
        lines
    }
}
