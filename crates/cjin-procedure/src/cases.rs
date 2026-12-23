use crate::{listed_as, undeclared_test_file};
use crate::prove::Run;
use crate::scope::{within, Scope};
use crate::select::Selection;
use cjin_cases::{RunnerConfig, TestCase, TestKind, TestRoot};
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_rows::Row;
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
            FileKind::Target => scope.owns(id, level, self.holder.as_deref().unwrap_or(&self.file)),
            FileKind::Undeclared | FileKind::Untold => scope.runs_undeclared(id, level, &self.file),
        }
    }
}

impl Run<'_> {
    fn feedback_targets(&self, files: &BTreeSet<String>) -> BTreeMap<String, BTreeSet<String>> {
        let mut wanted = BTreeMap::<String, BTreeSet<String>>::new();
        for runner in &self.world.config.runners {
            for file in files.iter().filter(|file| runner.lists(file)) {
                let targets = wanted.entry(runner.name.clone()).or_default();
                if matches!(runner.kind.as_str(), "pytest" | "swift") {
                    targets.insert(file.clone());
                } else {
                    targets.extend(runner.roots.iter().filter(|root| cjin_cases::path_within(&root.path, file))
                        .map(|root| root.path.clone()));
                }
            }
        }
        wanted
    }

    pub(crate) fn list(&mut self, selections: &[(String, String, &Selection)], report: &mut Report) -> Result<(), String> {
        let without_level = self.scope.without_level(self.world, self.ask)?;
        let mut wanted = self.feedback_targets(&without_level);
        let mut wants: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
        for (id, level, picked) in selections {
            for (runner, _, target) in self.needed(id, picked)? {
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
        let picked = |test: &str| {
            let file = world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner)).map(|case| case.file());
            selections.iter().any(|(id, level, selection)| {
                selection.ids.contains_key(test) || file.as_ref().is_some_and(|file| {
                    selection.files.contains_key(file) || selection.all.is_some() && self.scope.owns(id, level, file)
                })
            })
        };
        let (mut tests, _, ignored, refused) = cjin_discovery::discover_picked(
            &configs, &|kind| runners.runner(kind), &|roots| runners.prebuild(roots), &current, world.store, &picked,
        )?;
        if !refused.tracer_faulted.is_empty() {
            report.add_slower_path(cjin_report::SlowerReason::Untraced, self.bound.now());
        }
        for (_, message) in &refused.faulted {
            report.add_fault(cjin_cases::ToolFault::from_text(message).unwrap_or_else(cjin_cases::ToolFault::internal));
        }
        if !refused.faulted.is_empty() {
            let lines = refused.faulted.iter().map(|(source, message)| format!("{source}: {message}"));
            report.refusal = Some(report.refusal.take().into_iter().chain(lines).collect::<Vec<_>>().join("\n"));
        }
        let stopped = refused.stopped.clone();
        self.remember_listings(&configs, &refused)?;
        let mut gone = None;
        if let Some(fatal) = refused.fatal {
            if stopped.is_none() {
                report.findings.extend(refused.findings);
                return Err(fatal);
            }
            if fatal.starts_with("1:") {
                gone = Some(fatal);
            } else {
                let fault = fatal.trim_start_matches("4:");
                report.add_fault(cjin_cases::ToolFault::from_text(fault).unwrap_or_else(cjin_cases::ToolFault::internal));
                report.refusal = Some(report.refusal.take().into_iter().chain([fault.to_owned()]).collect::<Vec<_>>().join("\n"));
            }
        }
        let stopped_root = stopped.as_ref().map(|(source, _)| format!("{source}:"));
        for message in refused.messages {
            if stopped_root.as_ref().is_none_or(|root| !message.starts_with(root.as_str())) && !report.findings.contains(&message) {
                report.findings.push(message);
            }
        }
        self.failed.extend(refused.failed.iter().filter(|source| stopped.as_ref().is_none_or(|(root, _)| root != *source)).cloned());
        report.findings.extend(refused.findings);
        self.unlisted.extend(refused.pending.iter().map(|(case, _)| case.clone()));
        report.pending.extend(refused.pending);
        if let Some((_, stop)) = stopped {
            return Err(gone.unwrap_or(stop));
        }
        self.ignored.extend(ignored.iter().cloned());
        if self.ask.include_ignored {
            tests.extend(ignored.iter().filter_map(|test| configs.iter().find_map(|runner| TestCase::parse(test, runner))));
        }
        for runner in &configs {
            for root in &runner.roots {
                self.listed.entry(format!("{}:{}", runner.name, root.path)).or_default();
            }
        }
        let mut undeclared: BTreeSet<String> = BTreeSet::new();
        let mut unplaced: BTreeSet<String> = BTreeSet::new();
        for case in tests {
            let Some(config) = world.config.runner(&case.runner).cloned() else { continue };
            let file = runners.runner(&config.kind).file_of(&case)?;
            let unit = matches!(&case.kind, TestKind::Cargo { kind, .. } if kind == "unit" || kind == "bin");
            let mut holder = None;
            let kind = if file.ends_with('/') {
                unplaced.insert(case.id.clone());
                holder = runners.runner(&config.kind).holder_of(&case).filter(|h| self.scope.declared.contains_key(h));
                match holder.is_some() || self.scope.target_level(&file).is_some() {
                    true => FileKind::Target,
                    false if unit => FileKind::Product,
                    false => FileKind::Untold,
                }
            } else if undeclared_test_file(
                &file,
                &self.scope.declared,
                listed_as(&case, &file, runners.runner(&config.kind)),
            ) {
                undeclared.insert(file.clone());
                FileKind::Undeclared
            } else if self.scope.declared.contains_key(&file) {
                FileKind::Declared
            } else {
                FileKind::Product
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
                "Ting could not place {} listed tests in a file: {}; each belongs to its test target as a whole, runs at the \
                 lowest level its test files declare (or the lowest configured level if none do), and runs when any file the \
                 target is built from changes. The cause is Ting's index, not the repository.",
                unplaced.len(), unplaced.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        self.note_without_level(&undeclared, &without_level, report);
        let quiet = undeclared.iter().filter(|f| self.scope.admits(f, None) && !self.scope.touches(f)).count();
        self.scope.undeclared.extend(undeclared);
        if quiet > 0 {
            report.findings.push(format!("{quiet} test files declare no level; the change does not reach them."));
        }
        report.findings.extend(self.empty_declared());
        Ok(())
    }

    fn note_without_level(&mut self, listed: &BTreeSet<String>, candidates: &BTreeSet<String>, report: &mut Report) {
        let mut count = 0;
        for file in listed.intersection(candidates) {
            if !self.named.insert(file.clone()) {
                continue;
            }
            count += 1;
            report.findings.push(format!("{file} declares no level and lies in no zone, and jin.toml's levels have no level \
                above the zones, so it has no level to run at and is left out. Fix one of two ways: add its path to the zone \
                whose code it tests (paths = [..., {file:?}] in that [[zone]] of jin.toml), or add a level above the zones \
                to jin.toml's levels."));
        }
        match count {
            0 => {}
            1 => report.findings.push("1 test file was left out: it declares no level and has no level to run at.".into()),
            n => report.findings.push(format!("{n} test files were left out: they declare no level and have no level to run at.")),
        }
    }

    pub(crate) fn needed(&self, id: &str, picked: &Selection) -> Result<Vec<(String, String, String)>, String> {
        let touched = self.scope.touched_undeclared();
        let mut out = Vec::new();
        for runner in &self.world.config.runners {
            for root in &runner.roots {
                for target in targets(&self.scope, id, runner, &root.path, picked).0 {
                    let inside = |path: &str| within(std::slice::from_ref(&target), path);
                    let named_file = picked.files.keys().chain(picked.uncertain.keys()).any(|file| inside(file))
                        || self.picked_input(runner, &target, picked)?;
                    let named_id = picked.ids.keys().filter_map(|test| TestCase::parse(test, runner)).any(|case| inside(&id_path(&case)));
                    let undeclared = touched.iter().any(|file| inside(file) && self.scope.overlaps(id, file));
                    if picked.all.is_some() || named_file || named_id || undeclared {
                        out.push((runner.name.clone(), root.path.clone(), target));
                    }
                }
            }
        }
        Ok(out)
    }

    pub(crate) fn listing_failed(&self, source: &str) -> Result<Option<String>, String> {
        crate::listing_failed::listing_failed(
            self.world.store, &self.scope.states, &self.scope.left_out, &self.scope.left_out_folders, source,
            &self.skipped_listings,
        )
    }

    pub(crate) fn cases(&mut self, id: &str, level: &str, picked: &Selection, report: &mut Report)
        -> Result<(Vec<(TestCase, Vec<String>)>, Vec<(TestCase, Vec<String>)>), String> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut doubtful = Vec::new();
        for listed in self.listed.values().flatten() {
            if !listed.belongs_to(&self.scope, id, level) || !seen.insert(listed.case.id.clone()) {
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
        for (listed, _) in out.iter().chain(&doubtful) {
            if listed.kind == FileKind::Undeclared && self.named.insert(listed.file.clone()) {
                report.findings.push(self.scope.level_line(self.world.top, &listed.file, &self.world.config.levels));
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

    pub(crate) fn failed_for(&self, id: &str, level: &str) -> Option<&String> {
        self.wants.get(&(id.to_string(), level.to_string()))?.iter().find(|source| self.failed.contains(*source))
    }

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

    fn target_reached(&self, id: &str, level: &str, case: &TestCase, file: &str, picked: &Selection) -> Option<String> {
        let folder = [file.trim_end_matches('/').to_string()];
        let changed = self.scope.changed.get(&(id.to_string(), level.to_string()));
        let mut files = picked.files.keys().chain(picked.uncertain.keys()).chain(changed.into_iter().flat_map(|c| c.files.iter()));
        files.any(|f| self.target_contains(case, &folder, f)).then(|| format!("a file of its test target {} changed or was reached; Ting could not place it in a file", folder[0]))
    }

    pub(crate) fn files_of(&self) -> BTreeMap<&str, &str> {
        self.listed.values().flatten().map(|l| (l.case.id.as_str(), l.file.as_str())).collect()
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
    let paths = &scope.node(id).paths;
    if id != ROOT && matches!(runner.kind.as_str(), "pytest" | "swift") && !within(paths, root) {
        return paths.iter().filter(|path| inside(path)).cloned().collect();
    }
    vec![root.to_string()]
}

pub(crate) fn id_path(case: &TestCase) -> String {
    match &case.kind {
        TestKind::Pytest { node } | TestKind::Swift { node } => node.split("::").next().unwrap_or(node).to_string(),
        TestKind::Cargo { root, .. } => root.clone(),
    }
}
