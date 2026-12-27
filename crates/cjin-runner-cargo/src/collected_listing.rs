use super::{artifacts, build_level_rows, cargo_list::cargo_list, listing_fault::listing_fault, rows_from_dep_info, Cargo, WT};
use super::{binary_listings::BinaryListings, listing_untracked::listing_untracked, target_src::target_src};
use cjin_cases::RunnerConfig;
use cjin_runner::{Discovery, ListingError, RunFault};
use std::collections::{BTreeMap, BTreeSet};

impl Cargo<'_> {
    pub(super) fn collected_listing(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let ctx = &self.ctx;
        let build = self.build_with_dep_info(root, "listing-timeout")
            .map_err(|e| self.bound_faults.attach_listing(root, super::plan_fault::plan_fault(self.store.read_only, e)))?;
        let mut listed = BinaryListings::default();
        let pending = |message, tests| ListingError::Pending { message, tracer_fault: false, tests, stop: None, fault: None };
        let missing_dep_info = |message, tests| ListingError::Pending { message, tracer_fault: true, tests, stop: None, fault: None };
        let faulted = |error, tests| self.bound_faults.attach_listing(root, listing_fault(error, tests));
        if let Some(why) = &build.unknown {
            return Err(missing_dep_info(why.clone(), Vec::new()));
        }
        let top = ctx.evaluator.top();
        let targets = self.package_targets(root).map_err(|e| faulted(e, Vec::new()))?;
        let mut rows = build.graph.clone();
        rows.extend(build.library.iter().cloned());
        let mut compiled: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (target, binary) in &build.binaries {
            let harness_start = rows.len();
            rows.extend(self.outputs.lock().unwrap_or_else(|e| e.into_inner()).harness(self, binary)?
                .ok_or_else(|| pending(artifacts::Artifacts::missing_harness(binary), listed.tests.clone()))?);
            let names = cargo_list(binary, &top.join(root), &self.bound_faults, root).map_err(|e| match e {
                RunFault::Failed(message) if message.starts_with("1:") => ListingError::Fatal(message),
                e => faulted(e, listed.tests.clone()),
            })?;
            let (kind, name) = target.split_once('/').unwrap_or_default();
            let source = target_src(&targets, top, kind, name).unwrap_or_else(|| {
                cjin_cases::path_join(root, if kind == "test" { "tests" } else { "src" })
            });
            listed.add(&format!("{}:{root}/{target}", runner.name), source, names);
            let info = binary.with_extension("d");
            let Some(read) = rows_from_dep_info(&info, &build.workspace, &build.target_dir, ctx.evaluator, ctx.tracked)? else {
                return Err(missing_dep_info(format!("{}: the dep-info Cargo wrote for {root}/{target} is gone, so what it was built from is unknown. Prove again when no other cargo is building in {}.",
                    info.display(), build.target_dir.display()), listed.tests.clone()));
            };
            let files: BTreeSet<String> = read.iter().filter(|r| r.kind == WT).map(|r| r.name.clone()).collect();
            if let Some(normal) = build.normal.get(target) {
                self.modules.lock().unwrap_or_else(|e| e.into_inner())
                    .extend(files.iter().filter(|f| f.ends_with(".rs") && !normal.contains(*f)).cloned());
            }
            compiled.insert(target.clone(), files);
            rows.extend(read);
            let mut record = self.harness_graph(&build, root, kind, name)
                .map_err(|e| faulted(e, listed.tests.clone()))?;
            record.extend(build_level_rows(ctx, root));
            record.extend_from_slice(&rows[harness_start..]);
            record.sort();
            record.dedup();
            if build.untracked.is_empty() {
                self.keep_built_from(root, target, &record);
            }
        }
        if build.has_lib && !self.listing_only {
            let names = build.doc_names(self, root).map_err(|e| faulted(e, listed.tests.clone()))?;
            listed.tests.extend(names.iter().map(|name| format!("{}:{root}/doc/lib::{name}", runner.name)));
        }
        self.place(runner, &listed.tests, &compiled).map_err(|e| faulted(e, Vec::new()))?;
        rows.extend(build_level_rows(ctx, root));
        rows.extend(ctx.evaluator.list_rows(root));
        if listing_untracked(&mut rows, &build.untracked, ctx.tracked, ctx.evaluator) {
            self.keep_places(root, &listed.tests, &rows).map_err(|e| pending(e, Vec::new()))?;
        }
        if let Some(text) = self.store.refusal() {
            return Err(ListingError::Fatal(text));
        }
        Ok(Discovery { rows, tests: listed.tests, ignored: listed.ignored, uncollected: listed.uncollected })
    }
}
