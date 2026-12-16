//! Listing the tests the selections name, and sorting each into the node and level it belongs to (rulings 19, 31, 33).
use crate::declaration::declaration;
use crate::prove::Run;
use crate::scope::within;
use crate::select::Selection;
use cjin_cases::{RunnerConfig, TestCase, TestKind, TestRoot};
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_rows::Row;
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
    /// Lists every runner root the `selections` (node, level, selection) need, once each, no wider than each node
    /// (`targets`), and keeps what each lists under the folder it was listed for.
    /// Refuses (`3:`) when an undeclared test file in scope is reached by the change or is itself new or changed, with
    /// the line to add; counts the others in one line. Refuses when a new or changed declared test file was listed
    /// and holds no test (ruling 45).
    pub(crate) fn list(&mut self, selections: &[(String, String, &Selection)], report: &mut Report) -> Result<(), String> {
        let mut wanted: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut wants: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
        for (id, level, picked) in selections {
            for runner in &self.world.config.runners {
                for target in runner.roots.iter().flat_map(|root| self.targets(id, runner, &root.path, picked)) {
                    let inside = |path: &str| within(std::slice::from_ref(&target), path);
                    let named_file = picked.files.keys().chain(picked.uncertain.keys()).any(|file| inside(file));
                    let named_id = picked.ids.keys().filter_map(|test| TestCase::parse(test, runner)).any(|case| inside(&id_path(&case)));
                    if picked.all.is_some() || named_file || named_id {
                        wanted.entry(runner.name.clone()).or_default().insert(target.clone());
                        wants.entry((id.clone(), level.clone())).or_default().insert(format!("{}:{target}", runner.name));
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
            let path = id_path(&case);
            let listed_in = configs.iter().filter(|c| c.name == config.name).flat_map(|c| c.roots.iter().map(|r| &r.path))
                .filter(|target| within(std::slice::from_ref(*target), &path)).max_by_key(|target| target.len()).cloned();
            let Some(target) = listed_in else { continue };
            self.listed.entry(format!("{}:{target}", config.name)).or_default().push(Listed { case, file, kind });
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
        let empty = self.empty_declared();
        if !empty.is_empty() {
            return Err(format!("3:{}", empty.join("\n")));
        }
        Ok(())
    }

    /// The listed tests of node `id` at `level` that `picked` names, each with why: every test of a picked file and a
    /// test picked by its recorded reads alone by its own id (ruling 33); and apart, the tests of files Ting reaches
    /// only through uncertain edges, which ruling 39 may spare once their stored results are known (ruling 43). A test
    /// of an undeclared file is never among them. Says once per product file whose tests are among them that they run,
    /// what that costs and the fix (ruling 19).
    pub(crate) fn cases(&mut self, id: &str, level: &str, picked: &Selection, report: &mut Report)
        -> Result<(Vec<(TestCase, Vec<String>)>, Vec<(TestCase, Vec<String>)>), String> {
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
        let lowest = self.world.config.levels.first().cloned().unwrap_or_default();
        let selected: BTreeSet<String> = out.iter().chain(&doubtful).filter(|(l, _)| l.kind == FileKind::Product).map(|(l, _)| l.file.clone()).collect();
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

    /// The source (`runner:root`) of a listing that failed and that node `id` at `level` needed, if any.
    pub(crate) fn failed_for(&self, id: &str, level: &str) -> Option<&String> {
        self.wants.get(&(id.to_string(), level.to_string()))?.iter().find(|source| self.failed.contains(*source))
    }

    /// How many tests written in node `id` a refused listing left without a result (a test whose file cannot be
    /// told counts for every node its id's path shares files with).
    pub(crate) fn unlisted_in(&self, id: &str) -> usize {
        self.unlisted.iter().filter(|case| {
            let Some(runner) = self.world.config.runner(&case.runner) else { return false };
            if !self.scope.near(id, case) {
                return false;
            }
            let file = self.world.runners.runner(&runner.kind).file_of(case).ok();
            id == ROOT || file.is_none_or(|f| within(&self.scope.node(id).paths, &f))
        }).count()
    }

    /// Every listed test's file, by test id.
    pub(crate) fn files_of(&self) -> BTreeMap<&str, &str> {
        self.listed.values().flatten().map(|l| (l.case.id.as_str(), l.file.as_str())).collect()
    }

    /// The folders of `runner`'s root `root` to list for node `id`: none when they share no file; for a pytest root
    /// that holds a zone and more, only the zone's paths inside it, so a shared root is collected no wider than the
    /// scope; for the repository node, unless every test is picked, only the folders holding the files inside the root
    /// that `picked` names and the undeclared test files the change touches or reaches (the outermost of them), so the
    /// tests above the zones are collected no wider than the selection; for a swift root, unless every test is picked,
    /// the named files themselves, so only their test targets are built (ruling 42); otherwise the root itself. Which listed tests belong to the node is told by their files.
    fn targets(&self, id: &str, runner: &RunnerConfig, root: &str, picked: &Selection) -> Vec<String> {
        if !self.scope.overlaps(id, root) {
            return Vec::new();
        }
        let inside = |path: &str| within(&[root.to_string()], path);
        if id == ROOT && runner.kind == "pytest" && picked.all.is_none() {
            let reached: BTreeSet<&String> = self.scope.reach.values().flat_map(|reach| reach.tests.keys()).collect();
            let mut named: BTreeSet<String> = picked.files.keys().chain(picked.uncertain.keys()).filter(|f| inside(f)).cloned().collect();
            named.extend(picked.ids.keys().filter_map(|test| TestCase::parse(test, runner)).map(|case| id_path(&case)).filter(|p| inside(p)));
            named.extend(self.scope.guessed.iter().filter(|f| inside(f) && (reached.contains(f) || self.scope.moved.contains(*f))).cloned());
            let folders: BTreeSet<String> = named.iter()
                .map(|f| f.rsplit_once('/').map_or(String::new(), |(folder, _)| folder.to_string()))
                .map(|folder| if inside(&folder) { folder } else { root.to_string() }).collect();
            let outer: Vec<String> = folders.iter()
                .filter(|f| !folders.iter().any(|o| o != *f && within(std::slice::from_ref(o), f))).cloned().collect();
            return outer;
        }
        if runner.kind == "swift" && picked.all.is_none() {
            let reached: BTreeSet<&String> = self.scope.reach.values().flat_map(|reach| reach.tests.keys()).collect();
            let mut named: BTreeSet<String> = picked.files.keys().chain(picked.uncertain.keys()).filter(|f| inside(f)).cloned().collect();
            named.extend(picked.ids.keys().filter_map(|test| TestCase::parse(test, runner)).map(|case| id_path(&case)).filter(|p| inside(p)));
            named.extend(self.scope.guessed.iter().filter(|f| inside(f) && (reached.contains(f) || self.scope.moved.contains(*f))).cloned());
            return named.into_iter().collect();
        }
        let paths = &self.scope.node(id).paths;
        if id != ROOT && matches!(runner.kind.as_str(), "pytest" | "swift") && !within(paths, root) {
            return paths.iter().filter(|path| inside(path)).cloned().collect();
        }
        vec![root.to_string()]
    }
}

/// The path a test id names: a pytest node's or a swift test's file, a cargo test's package folder.
pub(crate) fn id_path(case: &TestCase) -> String {
    match &case.kind {
        TestKind::Pytest { node } | TestKind::Swift { node } => node.split("::").next().unwrap_or(node).to_string(),
        TestKind::Cargo { root, .. } => root.clone(),
    }
}
