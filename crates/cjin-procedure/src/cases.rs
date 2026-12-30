use crate::builds_from_once::BuildsFromOnce;
use crate::first_per_id::first_per_id;
use crate::name_listing_stops::name_listing_stops;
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
    pub(crate) fn list(&mut self, selections: &[(String, String, &Selection)], report: &mut Report) -> Result<Option<String>, RunFault> {
        let world = self.world;
        let (without_level, mut feedback) = self.feedback_wanted()?;
        let mut wanted = BTreeMap::<String, BTreeSet<String>>::new();
        let mut wants: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
        for (id, level, picked) in selections {
            for (runner, _, target) in self.needed(id, picked)? {
                wants.entry((id.clone(), level.clone())).or_default().insert(cjin_cases::source_key(&runner, &target));
                if let Some(roots) = feedback.get_mut(&runner) {
                    roots.remove(&target);
                }
                wanted.entry(runner).or_default().insert(target);
            }
        }
        for (key, sources) in wants {
            self.wants.entry(key).or_default().extend(sources);
        }
        self.reach_feedback(&wanted, &mut feedback)?;
        let configs = self.unlisted_configs(&wanted);
        let feedback_configs = self.unlisted_configs(&feedback);
        if configs.is_empty() && feedback_configs.is_empty() {
            return Ok(None);
        }
        let runners = world.runners;
        let current = |row: &Row| world.rows.current(row);
        let (mut tests, relisted, ignored, mut refused) = if configs.is_empty() {
            (Vec::new(), Vec::new(), Vec::new(), cjin_discovery::Refused::default())
        } else {
            let picked = |test: &str| {
                if selections.iter().any(|(_, _, s)| s.ids.contains_key(test)) { return true; }
                world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner))
                    .is_some_and(|case| self.picks_uncollected(selections, &case.file()))
            };
            cjin_discovery::discover_picked(
                &configs, &|kind| runners.runner(kind), &|roots| runners.prebuild(roots), &current, self.missing, &picked,
            ).inspect_err(|reason| {
                let _ = self.note_listing_drafts(&configs, Err(reason));
            })?
        };
        crate::report_listing_faults::report_listing_faults(report, &refused);
        crate::strand_uncollected::strand_uncollected(&world.config.runners, &current, self.missing, &mut refused.uncollected);
        if !refused.tracer_faulted.is_empty() {
            report.add_slower_path(cjin_report::SlowerReason::Untraced, self.bound.now());
        }
        if let Some(((text, sources), met)) = crate::temp_fault::temp_fault(&refused).zip(refused.temp_met) {
            self.temp_fault.get_or_insert((text, met));
            self.temp_sources.extend(sources);
        }
        let mut lines = Vec::new();
        for (source, message) in &refused.faulted {
            if self.temp_sources.contains(source) {
                continue;
            }
            report.add_fault(cjin_cases::ToolFault::from_text(message).unwrap_or_else(cjin_cases::ToolFault::internal));
            lines.push(format!("{source}: {message}"));
        }
        if !lines.is_empty() {
            report.refusal = Some(report.refusal.take().into_iter().chain(lines).collect::<Vec<_>>().join("\n"));
        }
        let stopped = refused.stopped.clone();
        if stopped.is_some() {
            self.listing_cut.visited = refused.visited.clone();
        }
        self.remember_listings(&configs, &refused, &relisted)?;
        crate::record_whole_listings::record_whole_listings(&mut self.listed, &refused);
        refused.failed.retain(|source| !self.temp_sources.contains(source));
        self.refused_roots.extend(crate::refused_roots::refused_roots(&refused));
        self.failed.extend(refused.failed.iter().filter(|source| stopped.as_ref().is_none_or(|(root, _, _)| root != *source)).cloned());
        let mut picked = None;
        for (index, file) in refused.uncollected.iter().enumerate() {
            if self.picks_uncollected(selections, &file.path) || self.builds_from_changed(selections, file) {
                self.picked_uncollected.insert(file.path.clone());
                picked.get_or_insert(index);
            }
        }
        let (stop_source, gone) = name_listing_stops(&mut refused, picked, &mut report.findings).unzip();
        self.unreadable_files.extend(refused.unreadable);
        self.uncollected_files.extend(refused.uncollected.into_iter().map(|file| file.path));
        for (source, _, cases) in refused.unkept {
            self.unkept_roots.insert(source);
            self.unlisted.extend(cases);
        }
        self.unlisted.extend(refused.pending.iter().map(|(case, _)| case.clone()));
        report.pending.extend(refused.pending);
        let cut = stopped.is_some();
        if !cut {
            tests.extend(self.list_feedback(&feedback_configs, report));
        }
        self.ignored.extend(ignored.iter().cloned());
        if self.ask.include_ignored {
            tests.extend(ignored.iter().filter_map(|test| configs.iter().find_map(|runner| TestCase::parse(test, runner))));
        }
        for runner in &configs {
            for root in &runner.roots {
                let source = cjin_cases::source_key(&runner.name, &root.path);
                if !self.temp_sources.contains(&source) && !self.unkept_roots.contains(&source)
                    && (!cut || self.listing_cut.visited.contains(&source) && !refused.failed.contains(&source)) {
                    self.listed.entry(source).or_default();
                }
            }
        }
        let classified = self.classify_listed(tests, &configs, &feedback_configs, &without_level, report);
        self.listing_cut.fatal_source = refused.fatal_source;
        self.listing_cut.stop_source = stop_source;
        if !cut {
            self.listing_cut.visited = refused.visited;
        }
        self.cut_listing(stopped, gone.as_ref(), classified, selections, report)?;
        report.findings.extend(self.empty_declared());
        Ok(gone)
    }

    pub(crate) fn needed(&self, id: &str, picked: &Selection) -> Result<Vec<(String, String, String)>, RunFault> {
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
