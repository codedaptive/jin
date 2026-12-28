use super::{artifacts, build_level_rows, cargo_list::cargo_list, listing_fault::listing_fault, rows_from_dep_info, Cargo, WT};
use super::{binary_listings::BinaryListings, dep_info_gone_programs::dep_info_gone_programs, inputs_not_known::inputs_not_known, listing_untracked::listing_untracked, target_src::target_src};
use cjin_cases::RunnerConfig;
use cjin_runner::{Discovery, ListingError, RunFault, StepFault};
use std::collections::{BTreeMap, BTreeSet};

fn harness_failure(error: StepFault, tests: &[String]) -> ListingError {
    match error {
        StepFault::Run(RunFault::Failed(message)) => ListingError::Fatal(message),
        other => listing_fault(other, tests.to_vec()),
    }
}

impl Cargo<'_> {
    pub(super) fn collected_listing(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        self.store.begin_listing();
        let result = self.judge_listing(runner, root);
        self.settle_listing(root, &result, self.store.listing_refused());
        let (result, beside) = super::refused_outcome::refused_outcome(root, result, self.store.end_listing());
        if let Some(met) = beside {
            self.bound_faults.record("\0store", met);
        }
        result
    }

    fn listing_since(&self, root: &str, now: std::time::Instant) -> std::time::Instant {
        self.build_started.lock().unwrap_or_else(|e| e.into_inner())
            .remove(root).map_or(now, |start| start.min(now))
    }

    fn judge_listing(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let ctx = &self.ctx;
        let started = cjin_execution::begin(ctx);
        let now = std::time::Instant::now();
        let build = self.build_with_dep_info(root, "listing-timeout", true);
        let since = self.listing_since(root, now);
        let build = build.map_err(|e| self.failed_listing_build(root, started, since, e))?;
        let untracked: Vec<String> = build.untracked.iter().cloned().collect();
        let list_failure = |e, tests: &[String]| {
            self.failed_lists.lock().unwrap_or_else(|e| e.into_inner()).insert(root.to_owned());
            match harness_failure(e, tests) {
                ListingError::Fatal(message) if !untracked.is_empty() => self.untracked_failure(root, &message, &untracked),
                other => other,
            }
        };
        let mut listed = BinaryListings::default();
        let pending = |message, tests| ListingError::Pending { message, tracer_fault: false, tests, stop: None, fault: None, changed: None };
        let inputs_unknown = |message, tests| ListingError::Pending { message, tracer_fault: true, tests, stop: None, fault: None, changed: None };
        let faulted = |error, tests| self.bound_faults.attach_listing(root, listing_fault(error, tests));
        let mut rows = build.graph.clone();
        rows.extend(build.library.iter().cloned());
        if let Some(why) = &build.unknown {
            let programs = dep_info_gone_programs(&build.binaries, std::path::Path::is_file);
            return Err(ctx.changed_first(started, since, root, &rows, &[], inputs_unknown(inputs_not_known(&programs, why), Vec::new())));
        }
        let top = ctx.evaluator.top();
        let targets = self.package_targets(root).map_err(|e| ctx.changed_first(started, since, root, &rows, &[], faulted(e, Vec::new())))?;
        let mut compiled = BTreeMap::new();
        let mut modules = BTreeSet::new();
        let mut records = Vec::new();
        for (target, binary) in &build.binaries {
            let harness_start = rows.len();
            let harness = self.outputs.lock().unwrap_or_else(|e| e.into_inner()).harness(self, binary);
            let harness = harness.map_err(|e| ctx.changed_first(started, since, root, &rows, &listed.tests, e.into()))?
                .ok_or_else(|| ctx.changed_first(started, since, root, &rows, &listed.tests, inputs_unknown(inputs_not_known(&[binary], &artifacts::Artifacts::missing_harness()), listed.tests.clone())))?;
            rows.extend(harness);
            let names = cargo_list(binary, &top.join(root), &self.bound_faults, root).map_err(|e| {
                let error = self.bound_faults.attach_listing(root, list_failure(e, &listed.tests));
                ctx.changed_first(started, since, root, &rows, &listed.tests, error)
            })?;
            let (kind, name) = target.split_once('/').unwrap_or_default();
            let source = target_src(&targets, top, kind, name).unwrap_or_else(|| {
                cjin_cases::path_join(root, if kind == "test" { "tests" } else { "src" })
            });
            listed.add(&format!("{}:{root}/{target}", runner.name), source, names);
            let info = binary.with_extension("d");
            let Some(read) = rows_from_dep_info(&info, &build.workspace, &build.target_dir, ctx.evaluator, ctx.tracked)
                .map_err(|e| ctx.changed_first(started, since, root, &rows, &listed.tests, e.into()))? else {
                let message = format!("{}: the dep-info Cargo wrote for {root}/{target} is gone, so what it was built from is unknown. Prove again when no other cargo is building in {}.",
                    info.display(), build.target_dir.display());
                return Err(ctx.changed_first(started, since, root, &rows, &listed.tests, inputs_unknown(inputs_not_known(&[binary], &message), listed.tests.clone())));
            };
            let files: BTreeSet<String> = read.iter().filter(|r| r.kind == WT).map(|r| r.name.clone()).collect();
            if let Some(normal) = build.normal.get(target) {
                modules.extend(files.iter().filter(|f| f.ends_with(".rs") && !normal.contains(*f)).cloned());
            }
            compiled.insert(target.clone(), files);
            rows.extend(read);
            let mut record = self.harness_graph(&build, root, kind, name)
                .map_err(|e| ctx.changed_first(started, since, root, &rows, &listed.tests, faulted(e, listed.tests.clone())))?;
            record.extend(build_level_rows(ctx, root));
            record.extend_from_slice(&rows[harness_start..]);
            record.sort();
            record.dedup();
            if build.untracked.is_empty() {
                records.push((target.clone(), record));
            }
        }
        if build.has_lib && !self.listing_only {
            let names = build.doc_names(self, root).map_err(|e| {
                let error = self.bound_faults.attach_listing(root, list_failure(e, &listed.tests));
                ctx.changed_first(started, since, root, &rows, &listed.tests, error)
            })?;
            listed.tests.extend(names.iter().map(|name| format!("{}:{root}/doc/lib::{name}", runner.name)));
        }
        rows.extend(build_level_rows(ctx, root));
        rows.extend(ctx.evaluator.list_rows(root));
        let keep = listing_untracked(&mut rows, &build.untracked, ctx.tracked, ctx.evaluator);
        let discovery = ctx.kept_listing(started, root, Discovery {
            rows, tests: listed.tests, ignored: listed.ignored, uncollected: listed.uncollected,
        })?;
        self.place(runner, &discovery.tests, &compiled)
            .map_err(|e| ctx.changed_first(started, since, root, &discovery.rows, &discovery.tests, faulted(e, Vec::new())))?;
        self.modules.lock().unwrap_or_else(|e| e.into_inner()).extend(modules);
        for (target, record) in records {
            self.keep_built_from(root, &target, &record);
        }
        if keep {
            self.keep_places(root, &discovery.tests, &discovery.rows)
                .map_err(|e| ctx.changed_first(started, since, root, &discovery.rows, &discovery.tests, pending(e, Vec::new())))?;
        }
        Ok(discovery)
    }
}

#[cfg(test)]
#[path = "collected_listing_tests.rs"]
mod tests;
