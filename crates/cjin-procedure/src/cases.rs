//! Listing the tests the selections name, and sorting each into the node and level it belongs to (rulings 19, 31, 33).
use crate::declaration::declaration;
use crate::prove::Run;
use crate::scope::{within, Scope};
use crate::select::Selection;
use cjin_cases::{RunnerConfig, TestCase, TestKind, TestRoot};
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_rows::Row;
use std::collections::{BTreeMap, BTreeSet};

/// A listed test, the file it is written in, how that file stands, and the declared source file holding it when Ting
/// could not place it in a file (`holder_of`).
#[derive(Clone)]
pub(crate) struct Listed {
    pub case: TestCase,
    pub file: String,
    pub kind: FileKind,
    pub holder: Option<String>,
}

/// A test file declaring its level; a file of product code holding tests (ruling 19); a test file with no
/// declaration (ruling 31), a Rust test module in a file of its own among them (ruling 77); a test Ting could not place
/// in a file, which belongs to its test target as a whole (ruling 81), at the level the target's declared test files
/// share (`Target`) or, when they declare different levels or none, at none (`Untold`: left out and named).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileKind {
    Declared,
    Product,
    Undeclared,
    Target,
    Untold,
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
            for (runner, _, target) in self.needed(id, picked) {
                wants.entry((id.clone(), level.clone())).or_default().insert(format!("{runner}:{target}"));
                wanted.entry(runner).or_default().insert(target);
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
        self.remember_listings(&configs, &refused)?;
        if let Some(fatal) = refused.fatal {
            return Err(fatal);
        }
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
        let mut unplaced: BTreeSet<String> = BTreeSet::new();
        let mut untold = Vec::new();
        for case in tests {
            let Some(config) = world.config.runner(&case.runner).cloned() else { continue };
            let file = runners.runner(&config.kind).file_of(&case)?;
            let unit = matches!(&case.kind, TestKind::Cargo { kind, .. } if kind == "unit" || kind == "bin");
            let mut holder = None;
            let kind = if file.ends_with('/') {
                unplaced.insert(case.id.clone());
                holder = runners.runner(&config.kind).holder_of(&case).filter(|h| self.scope.declared.contains_key(h));
                match self.scope.target_level(&file) {
                    _ if holder.is_some() => FileKind::Target,
                    Ok(_) => FileKind::Target,
                    Err(levels) if levels.is_empty() && unit => FileKind::Product,
                    Err(levels) => {
                        if self.scope.admits(&file, None) {
                            untold.push(untold_test(&case.id, &file, &levels));
                        }
                        FileKind::Untold
                    }
                }
            } else if self.scope.declared.contains_key(&file) {
                FileKind::Declared
            } else if !refuses_undeclared(&case, &file, runners.runner(&config.kind)) {
                FileKind::Product
            } else {
                undeclared.insert(file.clone());
                FileKind::Undeclared
            };
            let path = id_path(&case);
            let listed_in = configs.iter().filter(|c| c.name == config.name).flat_map(|c| c.roots.iter().map(|r| &r.path))
                .filter(|target| within(std::slice::from_ref(*target), &path) || path.ends_with('/') && within(&[path.trim_end_matches('/').to_string()], target))
                .max_by_key(|target| target.len()).cloned();
            let Some(target) = listed_in else { continue };
            self.listed.entry(format!("{}:{target}", config.name)).or_default().push(Listed { case, file, kind, holder });
        }
        if !unplaced.is_empty() {
            report.findings.push(format!(
                "Ting could not place {} listed tests in a file; each belongs to its test target as a whole and runs when \
                 any file the target is built from changes (ruling 81). The cause is Ting's index, not the repository.", unplaced.len()
            ));
        }
        report.findings.extend(untold);
        let (refuse, quiet): (Vec<&String>, Vec<&String>) = undeclared.iter().filter(|f| self.scope.admits(f, None))
            .partition(|f| self.scope.touches(f));
        if !refuse.is_empty() {
            let lines: Vec<String> = refuse.iter().map(|f| declaration(world.top, f, &world.config.levels)).collect();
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

    /// The runner roots node `id` needs listed for `picked`, each as (runner, configured root, the target listed in
    /// it): every target of a full run; otherwise one holding a picked file, a picked id's path, or an undeclared file
    /// the change touches in the node. The same for listing and planning.
    pub(crate) fn needed(&self, id: &str, picked: &Selection) -> Vec<(String, String, String)> {
        let touched = self.scope.touched_undeclared();
        let mut out = Vec::new();
        for runner in &self.world.config.runners {
            for root in &runner.roots {
                for target in targets(&self.scope, id, runner, &root.path, picked) {
                    let inside = |path: &str| within(std::slice::from_ref(&target), path);
                    let named_file = picked.files.keys().chain(picked.uncertain.keys()).any(|file| inside(file));
                    let named_id = picked.ids.keys().filter_map(|test| TestCase::parse(test, runner)).any(|case| inside(&id_path(&case)));
                    let undeclared = touched.iter().any(|file| inside(file) && self.scope.overlaps(id, file));
                    if picked.all.is_some() || named_file || named_id || undeclared {
                        out.push((runner.name.clone(), root.path.clone(), target));
                    }
                }
            }
        }
        out
    }

    /// Keeps, for each runner target this listing covered, whether its tests could be listed for the files of that
    /// target now: the cause when not, so that a plan made before the files change refuses for it and says why (ruling
    /// 78); nothing when they could, which clears an earlier failure of that target alone.
    fn remember_listings(&self, configs: &[RunnerConfig], refused: &cjin_discovery::Refused) -> Result<(), String> {
        for runner in configs {
            for target in &runner.roots {
                let source = format!("{}:{}", runner.name, target.path);
                if !refused.visited.contains(&source) {
                    continue;
                }
                let why = refused.failed.contains(&source).then(|| {
                    refused.messages.iter().find(|m| m.starts_with(&format!("{source}:"))).cloned().unwrap_or_else(|| format!("{source}: its listing failed"))
                });
                crate::listing::remember_listing(self.world.store, &self.scope.states, &source, why.as_deref())?;
            }
        }
        Ok(())
    }

    /// The cause a stored listing of a target sharing files with `source` (`runner:path`) failed with, when it failed
    /// for the files that target holds now (ruling 78).
    pub(crate) fn listing_failed(&self, source: &str) -> Result<Option<String>, String> {
        crate::listing::listing_failed(self.world.store, &self.scope.states, source)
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
                FileKind::Target => self.scope.owns(id, level, listed.holder.as_deref().unwrap_or(&listed.file)),
                FileKind::Undeclared | FileKind::Untold => false,
            };
            if !belongs || !seen.insert(listed.case.id.clone()) {
                continue;
            }
            let mut why: Vec<String> = picked.all.iter().cloned().collect();
            why.extend(picked.files.get(&listed.file).into_iter().flatten().cloned());
            why.extend(picked.ids.get(&listed.case.id).into_iter().flatten().cloned());
            if listed.file.ends_with('/') {
                why.extend(self.target_reached(id, level, &listed.case, &listed.file, picked));
            }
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

    /// Why a test of the test target whose folder is `file` (Ting could not place it in a file) is picked, if it is:
    /// a file inside the folder that the target is built from, as its runner resolves it now (or cannot tell), was
    /// picked, reached or changed for node `id` at `level` (ruling 81; k14 review).
    fn target_reached(&self, id: &str, level: &str, case: &TestCase, file: &str, picked: &Selection) -> Option<String> {
        let folder = [file.trim_end_matches('/').to_string()];
        let changed = self.scope.changed.get(&(id.to_string(), level.to_string()));
        let mut files = picked.files.keys().chain(picked.uncertain.keys()).chain(changed.into_iter().flat_map(|c| c.files.iter()));
        let kind = self.world.config.runner(&case.runner).map_or("", |r| r.kind.as_str());
        let member = |f: &String| self.world.runners.runner(kind).builds_from(case, f) != Some(false);
        files.any(|f| within(&folder, f) && member(f)).then(|| format!("a file of its test target {} changed or was reached; Ting could not place it in a file", folder[0]))
    }

    /// Every listed test's file, by test id.
    pub(crate) fn files_of(&self) -> BTreeMap<&str, &str> {
        self.listed.values().flatten().map(|l| (l.case.id.as_str(), l.file.as_str())).collect()
    }
}

/// The sources of `runner`'s root `root` to list for node `id`, the same for listing, sparing and planning: none when
/// they share no file; for the repository node's pytest root and for a swift root, unless every test is picked, the
/// source files of the runner's language (`.py`, `.swift`) inside the root that `picked` names and the undeclared files
/// the change touches, exactly (a swift root so only their test targets are needed, ruling 42), never a data file the
/// runner could not collect, and the folder of each test target a picked test Ting could not place in a file belongs to
/// (ruling 81); for a pytest or swift root that holds a zone and more, only the
/// zone's paths inside it, so a shared root is collected no wider than the scope; otherwise the root itself. Which
/// listed tests belong to the node is told by their files.
pub(crate) fn targets(scope: &Scope, id: &str, runner: &RunnerConfig, root: &str, picked: &Selection) -> Vec<String> {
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
            None => f.ends_with(source).then_some(f),
        }).collect::<BTreeSet<_>>().into_iter().collect();
    }
    let paths = &scope.node(id).paths;
    if id != ROOT && matches!(runner.kind.as_str(), "pytest" | "swift") && !within(paths, root) {
        return paths.iter().filter(|path| inside(path)).cloned().collect();
    }
    vec![root.to_string()]
}

/// Whether the listed test `case`, written in `file`, which declares no level, makes its file refused until it
/// declares its level (ruling 31): every test but a doc test and a Cargo library's or program's own test inside
/// product code (ruling 19; a Rust test module in a file of its own is not product code, ruling 77).
pub(crate) fn refuses_undeclared(case: &TestCase, file: &str, runner: &dyn cjin_runner::Runner) -> bool {
    match &case.kind {
        TestKind::Cargo { kind, .. } if kind == "doc" => false,
        TestKind::Cargo { kind, .. } if kind == "unit" || kind == "bin" => runner.is_test_module(file),
        _ => true,
    }
}

/// The path a test id names: a pytest node's or a swift test's file, a cargo test's package folder.
pub(crate) fn id_path(case: &TestCase) -> String {
    match &case.kind {
        TestKind::Pytest { node } | TestKind::Swift { node } => node.split("::").next().unwrap_or(node).to_string(),
        TestKind::Cargo { root, .. } => root.clone(),
    }
}

/// Why the test `test`, which Ting could not place in a file, is left out: the declared test files of its target
/// (`file`, its folder with a trailing `/`) declare `levels`, different ones or none, so its level cannot be told (ruling
/// 81).
fn untold_test(test: &str, file: &str, levels: &[String]) -> String {
    let why = if levels.is_empty() { "none of them declares a level".to_string() } else { format!("they declare different levels ({})", levels.join(", ")) };
    format!(
        "{test} is left out: Ting could not place it in a file, so it belongs to its test target {file} as a whole, and the \
         target's test files cannot give it a level: {why}. Its node's receipt stands only for the tests it holds (partial)."
    )
}
