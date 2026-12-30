use crate::builds_from_once::BuildsFromOnce;
use crate::first_per_id::first_per_id;
use crate::prove::Run;
use crate::scope::{within, Scope};
use crate::selection::Selection;
use cjin_cases::{RunnerConfig, TestCase, TestKind};
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_rows::Row;
use cjin_runner::RunFault;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone)]
pub(crate) struct Listed {
    pub case: TestCase,
    pub file: String,
    pub kind: FileKind,
    pub holder: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileKind {
    Declared,
    Product,
    Undeclared,
    Target,
    Untold,
}

impl Listed {
    pub(crate) fn belongs_to(&self, scope: &Scope, id: &str, level: &str) -> bool {
        match self.kind {
            FileKind::Declared => scope.owns(id, level, &self.file),
            FileKind::Product => scope.owns_product(id, level, &self.file),
            FileKind::Target => self.undeclared_file(scope).map_or_else(
                || scope.owns(id, level, self.holder.as_deref().unwrap_or(&self.file)),
                |holder| scope.runs_undeclared(id, level, holder),
            ),
            FileKind::Undeclared | FileKind::Untold => scope.runs_undeclared(id, level, &self.file),
        }
    }
}

impl Run<'_> {
    pub(crate) fn listing_failed(&self, source: &str) -> Result<Option<String>, String> {
        crate::listing_failed::listing_failed(
            self.world.store, &|row: &Row| self.world.rows.current(row), &self.world.config.runners, source,
            &self.skipped_listings,
        )
    }

    pub(crate) fn cases(&mut self, id: &str, level: &str, picked: &Selection, report: &mut Report)
        -> Result<(Vec<(TestCase, Vec<String>)>, Vec<(TestCase, Vec<String>)>), String> {
        let mut out = Vec::new();
        let once = BuildsFromOnce::new(self.world.config, self.world.runners);
        let mut doubtful = Vec::new();
        for listed in first_per_id(self.listed.values().flatten(), |listed| listed.belongs_to(&self.scope, id, level)) {
            let why = self.why_listed(&once, id, level, listed, picked);
            if !why.is_empty() {
                out.push((listed.clone(), why));
            } else if let Some(why) = picked.uncertain.get(&listed.file) {
                doubtful.push((listed.clone(), why.clone()));
            }
        }
        for (listed, _) in out.iter().chain(&doubtful) {
            if let Some(file) = listed.undeclared_file(&self.scope).filter(|file| !file.ends_with('/') && self.named.insert(file.to_string())) {
                report.findings.push(self.scope.level_line(self.world.top, file, &self.world.config.levels));
            }
        }
        let lowest = self.world.config.levels.first().cloned().unwrap_or_default();
        let selected: BTreeSet<String> = out.iter().chain(&doubtful)
            .filter(|(l, _)| l.kind == FileKind::Product).map(|(l, _)| l.file.clone()).collect();
        for file in selected {
            let count = self.listed.values().flatten().filter(|l| l.file == file && l.kind == FileKind::Product).count();
            if self.product.insert(file.clone()) {
                report.findings.push(format!(
                    "{file} holds {count} tests inside product code; they run as {lowest} tests of the file. Cost: an edit to a test \
                     changes the product file, so every result that reaches it goes stale. Fix: move the test bodies to a sibling \
                     test file that declares its level (in Rust, `#[cfg(test)] mod tests;` with the bodies in tests.rs, which keeps \
                     access to private items)."
                ));
            }
        }
        let strip = |list: Vec<(Listed, Vec<String>)>| list.into_iter().map(|(listed, why)| (listed.case, why)).collect();
        Ok((strip(out), strip(doubtful)))
    }

    pub(crate) fn failed_for(&self, id: &str, level: &str) -> Option<&String> {
        self.wants.get(&(id.to_string(), level.to_string()))?.iter().find(|source| self.failed.contains(*source))
    }

    pub(crate) fn unlisted_in(&self, id: &str) -> Result<usize, RunFault> {
        let mut count = 0;
        for case in self.unlisted.iter().filter(|case| self.scope.near(id, case)) {
            let Some(runner) = self.world.config.runner(&case.runner) else { continue };
            match self.world.runners.runner(&runner.kind).file_of(case) {
                Err(stop @ RunFault::Stopped(..)) => return Err(stop),
                Ok(file) if id != ROOT && !within(&self.scope.node(id).paths, &file) => continue,
                _ => count += 1,
            }
        }
        Ok(count)
    }

    pub(crate) fn files_of(&self) -> BTreeMap<&str, &str> {
        first_per_id(self.listed.values().flatten(), |_| true).into_iter()
            .map(|entry| (entry.case.id.as_str(), entry.file.as_str())).collect()
    }
}

pub(crate) fn targets(scope: &Scope, id: &str, runner: &RunnerConfig, root: &str, picked: &Selection) -> (Vec<String>, Vec<String>) {
    reach(scope, id, runner, root, picked).into_iter()
        .partition(|target| !crate::left_out_root::left_out_root(target, &scope.left_out, &scope.left_out_folders))
}

fn reach(scope: &Scope, id: &str, runner: &RunnerConfig, root: &str, picked: &Selection) -> Vec<String> {
    if !scope.overlaps(id, root) {
        return Vec::new();
    }
    let inside = |path: &str| within(&[root.to_string()], path);
    if picked.all.is_none() && (id == ROOT && runner.kind == "pytest" || runner.kind == "swift") {
        let source = if runner.kind == "swift" { ".swift" } else { ".py" };
        let mut named: BTreeSet<String> = picked.files.keys().chain(picked.uncertain.keys()).filter(|f| inside(f)).cloned().collect();
        named.extend(picked.ids.keys().filter_map(|test| TestCase::parse(test, runner)).map(|case| id_path(&case)).filter(|p| inside(p)));
        named.extend(scope.touched_undeclared().into_iter().filter(|f| inside(f) && scope.overlaps(id, f)));
        return named.into_iter().filter_map(|f| match f.strip_suffix('/') {
            Some(folder) => Some(folder.to_string()),
            None => (f.ends_with(source) && scope.states.file(&f) != cjin_rows::ABSENT).then_some(f),
        }).collect::<BTreeSet<_>>().into_iter().collect();
    }
    crate::node_parts::node_parts(&scope.tree, id, runner, root)
}

pub(crate) fn id_path(case: &TestCase) -> String {
    match &case.kind {
        TestKind::Pytest { node } | TestKind::Swift { node } => node.split("::").next().unwrap_or(node).to_string(),
        TestKind::Cargo { root, .. } => root.clone(),
    }
}
