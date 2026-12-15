//! Listing the tests the selections name, and sorting each into the node and level it belongs to (rulings 19, 31, 33).
use crate::declaration::declaration;
use crate::prove::Run;
use crate::scope::within;
use crate::select::Selection;
use cjin_cases::{RunnerConfig, TestCase, TestKind, TestRoot};
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_rows::{Row, LIST, STAT, WT};
use std::collections::{BTreeMap, BTreeSet};

/// A listed test, the file it is written in, and how that file stands.
#[derive(Clone)]
pub(crate) struct Listed {
    pub case: TestCase,
    pub file: String,
    pub kind: FileKind,
}

/// A test file declaring its level; a file of product code holding tests (ruling 19); a test file with no
/// declaration (ruling 31).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileKind {
    Declared,
    Product,
    Undeclared,
}

impl Run<'_> {
    /// Lists every runner root the `selections` (node, level, selection) need, once each, and keeps what each lists.
    /// Refuses (`3:`) when an undeclared test file in scope is reached by the change or is itself new or changed, with
    /// the line to add; counts the others in one line.
    pub(crate) fn list(&mut self, selections: &[(String, String, &Selection)], report: &mut Report) -> Result<(), String> {
        let mut wanted: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut wants: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
        for (id, level, picked) in selections {
            for runner in &self.world.config.runners {
                for root in runner.roots.iter().map(|r| &r.path).filter(|root| self.in_node(id, root)) {
                    let named_file = picked.files.keys().chain(picked.uncertain.keys()).any(|file| within(std::slice::from_ref(root), file));
                    let named_id = picked.ids.keys().any(|test| self.id_root(runner, test).as_deref() == Some(root.as_str()));
                    if picked.all.is_some() || named_file || named_id {
                        wanted.entry(runner.name.clone()).or_default().insert(root.clone());
                        wants.entry((id.clone(), level.clone())).or_default().insert(format!("{}:{root}", runner.name));
                    }
                }
            }
        }
        for (key, sources) in wants {
            self.wants.entry(key).or_default().extend(sources);
        }
        let configs: Vec<RunnerConfig> = self.world.config.runners.iter().filter_map(|runner| {
            let roots: Vec<TestRoot> = wanted.get(&runner.name).into_iter().flatten()
                .filter(|root| !self.listed.contains_key(&format!("{}:{root}", runner.name)))
                .map(|root| TestRoot::from(root.as_str())).collect();
            (!roots.is_empty()).then(|| RunnerConfig { roots, ..runner.clone() })
        }).collect();
        if configs.is_empty() {
            return Ok(());
        }
        let world = self.world;
        let runners = world.runners;
        let current = |row: &Row| world.rows.current(row);
        let (tests, _, ignored, refused) = cjin_discovery::discover_all(
            &configs, &|kind| runners.runner(kind), &|roots| runners.prebuild(roots), &current, world.store,
        )?;
        if !refused.messages.is_empty() {
            self.proved.tracer_fault |= refused.tracer_fault;
            let joined = report.refusal.take().into_iter().chain(refused.messages).collect::<Vec<_>>().join("\n");
            report.refusal = Some(joined);
        }
        self.gone |= !refused.findings.is_empty();
        self.failed.extend(refused.failed.iter().cloned());
        report.findings.extend(refused.findings);
        self.unlisted.extend(refused.pending.iter().map(|(case, _)| case.clone()));
        report.pending.extend(refused.pending);
        report.findings.extend(ignored);
        for runner in &configs {
            for root in &runner.roots {
                self.listed.entry(format!("{}:{}", runner.name, root.path)).or_default();
            }
        }
        let mut undeclared: BTreeSet<String> = BTreeSet::new();
        for case in tests {
            let Some(config) = world.config.runner(&case.runner).cloned() else { continue };
            let file = runners.runner(&config.kind).file_of(&case)?;
            let kind = if self.scope.declared.contains_key(&file) {
                FileKind::Declared
            } else if matches!(&case.kind, TestKind::Cargo { kind, .. } if kind == "unit" || kind == "doc") {
                FileKind::Product
            } else {
                undeclared.insert(file.clone());
                FileKind::Undeclared
            };
            let Some(root) = self.id_root(&config, &case.id) else { continue };
            self.listed.entry(format!("{}:{root}", config.name)).or_default().push(Listed { case, file, kind });
        }
        let reached: BTreeSet<&String> = self.scope.reach.values().flat_map(|reach| reach.tests.keys()).collect();
        let changed: BTreeSet<&String> = self.scope.changed.values().flat_map(|c| c.files.iter()).collect();
        let (refuse, quiet): (Vec<&String>, Vec<&String>) = undeclared.iter().filter(|f| self.scope.admits(f, None))
            .partition(|f| reached.contains(f) || changed.contains(f));
        if !refuse.is_empty() {
            let lines: Vec<String> = refuse.iter().map(|f| declaration(f, &world.config.levels)).collect();
            return Err(format!("3:{}", lines.join("\n")));
        }
        if !quiet.is_empty() {
            report.findings.push(format!("{} test files declare no level; the change does not reach them.", quiet.len()));
        }
        Ok(())
    }

    /// The listed tests of node `id` at `level` that `picked` names, each with why: every test of a picked file, a
    /// test of a file Ting reaches only through uncertain edges when no earlier run recorded what it reads (ruling
    /// 39), and a test picked by its recorded reads alone by its own id (ruling 33). A test of an undeclared file is
    /// never among them. Says once per product file whose tests are among them that they run, what that costs and the
    /// fix (ruling 19).
    pub(crate) fn cases(&mut self, id: &str, level: &str, picked: &Selection, report: &mut Report)
        -> Result<Vec<(TestCase, Vec<String>)>, String> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut doubtful = Vec::new();
        for listed in self.listed.values().flatten() {
            let belongs = match listed.kind {
                FileKind::Declared => self.scope.owns(id, level, &listed.file),
                FileKind::Product => self.scope.owns_product(id, level, &listed.file),
                FileKind::Undeclared => false,
            };
            if !belongs || !seen.insert(listed.case.id.clone()) {
                continue;
            }
            let mut why: Vec<String> = picked.all.iter().cloned().collect();
            why.extend(picked.files.get(&listed.file).into_iter().flatten().cloned());
            why.extend(picked.ids.get(&listed.case.id).into_iter().flatten().cloned());
            if !why.is_empty() {
                why.dedup();
                out.push((listed.clone(), why));
            } else if let Some(why) = picked.uncertain.get(&listed.file) {
                doubtful.push((listed.clone(), why.clone()));
            }
        }
        if !doubtful.is_empty() {
            let ids: Vec<String> = doubtful.iter().map(|(l, _)| l.case.id.clone()).collect();
            let regs = self.world.store.registrations_of(&ids)?;
            let groups = cjin_store::groups_for(self.world.store, regs.by_test.values().flatten().flat_map(|(_, rows)| rows))?;
            let read = |test: &str| regs.by_test.get(test).into_iter().flatten()
                .any(|(_, rows)| cjin_diff::expand_groups(rows, &groups).iter().any(|r| matches!(r.kind.as_str(), WT | STAT | LIST)));
            out.extend(doubtful.into_iter().filter(|(l, _)| !read(&l.case.id)));
        }
        let lowest = self.world.config.levels.first().cloned().unwrap_or_default();
        let selected: BTreeSet<String> = out.iter().filter(|(l, _)| l.kind == FileKind::Product).map(|(l, _)| l.file.clone()).collect();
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
        Ok(out.into_iter().map(|(listed, why)| (listed.case, why)).collect())
    }

    /// The source (`runner:root`) of a listing that failed and that node `id` at `level` needed, if any.
    pub(crate) fn failed_for(&self, id: &str, level: &str) -> Option<&String> {
        self.wants.get(&(id.to_string(), level.to_string()))?.iter().find(|source| self.failed.contains(*source))
    }

    /// How many tests of runner roots in node `id` a refused listing left without a result.
    pub(crate) fn unlisted_in(&self, id: &str) -> usize {
        self.unlisted.iter().filter(|case| {
            let runner = self.world.config.runner(&case.runner);
            runner.and_then(|r| self.id_root(r, &case.id)).is_some_and(|root| self.in_node(id, &root))
        }).count()
    }

    /// Every listed test's file, by test id.
    pub(crate) fn files_of(&self) -> BTreeMap<&str, &str> {
        self.listed.values().flatten().map(|l| (l.case.id.as_str(), l.file.as_str())).collect()
    }

    /// Whether runner root `root` lies in node `id` (every root lies in the repository node).
    fn in_node(&self, id: &str, root: &str) -> bool {
        id == ROOT || within(&self.scope.node(id).paths, root)
    }

    /// The root of `runner` a stored test id was listed in, read from the id alone.
    fn id_root(&self, runner: &RunnerConfig, test: &str) -> Option<String> {
        let case = TestCase::parse(test, runner)?;
        let path = match &case.kind {
            TestKind::Cargo { root, .. } => root.clone(),
            TestKind::Pytest { node } => node.split("::").next().unwrap_or(node).to_string(),
        };
        runner.roots.iter().map(|r| r.path.clone()).find(|root| within(std::slice::from_ref(root), &path))
    }
}
