use crate::{holders, listing_pending, manifest_hash, once::once, place_listed, shown, Swift, Target};
use crate::{held_by, sole_source, stored_file, RunError, TestRun};
use cjin_cases::{path_within, RunnerConfig, TestCase};
use cjin_rows::WT;
use cjin_runner::{Chain, Discovery, ListingError, Runner, StepFault};
use cjin_ting::TingError;
use std::collections::BTreeSet;
use std::path::Path;

impl Runner for Swift<'_> {
    fn faults_left(&self) -> Vec<cjin_runner::MetFault> {
        cjin_runner::BoundFaults::drain_together(&[&self.bound_faults, &self.builds.bound_faults])
    }

    fn tool_versions(&self, runner: &RunnerConfig, root: &Path) -> Option<Vec<(String, String)>> { self.asked_versions(runner, root) }

    fn root_of(&self, runner: &RunnerConfig, case: &TestCase) -> Option<String> { self.case_root(runner, case) }

    fn ting_not_ready(&self) -> Option<TingError> { self.ting_failed.get().cloned() }

    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let since = std::time::Instant::now();
        let started = cjin_execution::begin(&self.ctx);
        let swift = self.swift(Some(runner));
        let key = self.package_key(runner, root).map_err(|e| self.ctx.changed_first(started, since, root, &[], &[], e.into()))?;
        let attach = |error| self.bound_faults.attach_listing(&key, error);
        let package = self.package_at(&swift, &key, &key)
            .and_then(|package| self.drop_stale_listing(&swift, package))
            .map_err(|e| self.ctx.changed_first(started, since, root, &[], &[], attach(e.into())))?;
        let all_tests: Vec<&Target> = package.targets.iter().filter(|t| t.test).collect();
        let targets: Vec<Target> = package.targets.iter()
            .filter(|t| t.test && (path_within(root, &t.folder) || path_within(&t.folder, root))).cloned().collect();
        let mut rows = vec![self.ctx.evaluator.now(WT, &cjin_cases::path_join(&package.root, "Package.swift"))];
        let pending = listing_pending::listing_pending;
        if targets.is_empty() {
            return self.ctx.kept_listing(started, root, Discovery { rows, tests: Vec::new(), ignored: Vec::new(), uncollected: Vec::new(), roles: Default::default() });
        }
        if self.planning {
            return Err(self.ctx.changed_first(started, since, root, &rows, &[], pending(format!(
                "{}: listing its tests needs a build, and a call that writes nothing builds nothing, so its tests are not yet known. Next: cjin prove.",
                shown(&package.root)
            ).into())));
        }
        let (_, read) = self.build(runner, &package, "listing-timeout")
            .map_err(|e| self.ctx.changed_first(started, since, root, &rows, &[], attach(e.into())))?;
        let mut untracked: BTreeSet<String> = read.into_values().flatten().collect();
        for target in &all_tests {
            let (members, extra) = self.covers_of(&swift, &package, target)
                .map_err(|e| self.ctx.changed_first(started, since, root, &rows, &[], attach(e.into())))?;
            if targets.iter().any(|t| t.name == target.name) {
                rows.extend(members);
                untracked.extend(extra);
            }
        }
        let scratch = self.scratch(&package.root).map_err(|e| self.ctx.changed_first(started, since, root, &rows, &[], e.into()))?;
        let listed = once(&self.listings, package.root.clone(), || {
            Ok::<_, StepFault>(self.listed_now(&swift, &scratch, &package.root))
        }).flatten().map_err(|e| self.ctx.changed_first(started, since, root, &rows, &[], attach(e.into())))?;
        let mut unplaced = Vec::new();
        let mut ours: Vec<(&str, &Target)> = Vec::new();
        for id in listed.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let module = id.split(['.', '/']).next().unwrap_or(id);
            if !all_tests.iter().any(|t| t.module == module) {
                unplaced.push(format!(
                    "{id}: swift test list named it, but no test target of {} has the module {module}, so Jin cannot tell \
                     whose test it is and the listing is incomplete.", shown(&package.root)
                ));
                continue;
            }
            if let Some(target) = targets.iter().find(|t| t.module == module) {
                ours.push((id, target));
            }
        }
        if !unplaced.is_empty() {
            return Err(self.ctx.changed_first(started, since, root, &rows, &[], pending(unplaced.join("\n").into())));
        }
        let (tests, new_holders, failed) = place_listed::place_listed(
            self.available_ting(), &runner.name, root, &targets, &ours, &self.placed,
            &|folder| cjin_runner::left_out_folder(folder, &self.left_out, self.ctx.tracked),
        );
        if let Some(error) = failed {
            let _ = self.ting_failed.set(error);
        }
        rows.extend(untracked.iter().map(|file| self.ctx.evaluator.now(WT, file)));
        rows.push(self.ctx.evaluator.now(cjin_rows::DECL, "platform"));
        rows.sort();
        rows.dedup();
        let roles = cjin_runner::test_file_roles(runner, &tests, &new_holders);
        let discovery = self.ctx.kept_listing(started, root, Discovery { rows, tests, ignored: Vec::new(), uncollected: Vec::new(), roles })?;
        if untracked.is_empty() {
            let folders: Vec<String> = targets.iter().map(|t| t.folder.clone()).collect();
            holders::save(self.ctx.state, &package.root, &manifest_hash(self.ctx.evaluator.top(), &package.root), &folders, &new_holders);
        }
        self.unplaced_holders.lock().unwrap_or_else(|e| e.into_inner()).extend(new_holders);
        Ok(discovery)
    }

    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        self.run_untraced(cases)
    }

    fn stored_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        Ok(stored_file::stored_file(self.ctx.config, self.ctx.evaluator.top(), self.ctx.state, case))
    }

    fn may_hold(&self, case: &TestCase, file: &str) -> Option<bool> {
        Some(held_by::held_by(&self.holders(case)?, file))
    }

    fn holder_of(&self, case: &TestCase) -> Option<String> {
        let holders = self.holders(case)?;
        sole_source::sole_source(&holders, &self.unplaced_target(case)?.1)
    }

    fn builds_from(&self, case: &TestCase, file: &str) -> Option<bool> {
        if self.planning {
            return self.would_build(case, file);
        }
        let runner = self.ctx.config.runner(&case.runner)?;
        let swift = self.swift(Some(runner));
        let package = self.drop_stale_listing(&swift, self.package(runner, &case.file()).ok()?).ok()?;
        let target = package.test_target_of(&case.file())?;
        let (rows, _) = self.covers_of(&swift, &package, target).ok()?;
        Some(rows.iter().any(|row| row.kind == WT && row.name == file))
    }

    fn chain(&self, _case: &TestCase) -> Chain {
        Chain::NoChain
    }
}
