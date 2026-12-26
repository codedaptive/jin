use super::{artifacts, build_level_rows, cargo_list::cargo_list, listing_fault::listing_fault, rows_from_dep_info, Cargo, RunError, TestCase, TestKind, TestRun, WT};
use super::{binary_listings::BinaryListings, listing_untracked::listing_untracked, target_src::target_src};
use cjin_cases::RunnerConfig;
use cjin_runner::{Chain, Discovery, ListingError, MetFault, RunFault, Runner, Uncollected};
use std::collections::{BTreeMap, BTreeSet};

impl Runner for Cargo<'_> {
    fn tool_versions(&self, _runner: &RunnerConfig, root: &std::path::Path) -> Option<Vec<(String, String)>> {
        self.learned_versions(root)
    }

    fn root_of(&self, _runner: &RunnerConfig, case: &TestCase) -> Option<String> {
        self.version_root(case)
    }

    fn ting_not_ready(&self) -> Option<cjin_ting::TingError> { self.ting_failed.get().cloned() }

    fn file_of(&self, case: &TestCase) -> Result<String, RunFault> {
        self.test_file(case)
    }

    fn stored_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        self.stored_file(case)
    }

    fn kept_file_of(&self, case: &TestCase) -> Result<Option<String>, String> {
        self.kept_file(case)
    }

    fn is_test_module(&self, file: &str) -> bool {
        Cargo::is_test_module(self, file)
    }

    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let (discovery, uncollected) = self.list_collected(runner, root)?;
        if uncollected.is_empty() {
            return Ok(discovery);
        }
        let message = uncollected.into_iter().map(|u| {
            format!("Listing {root}: cargo could not list {}:\n{}", u.path, u.output)
        }).collect::<Vec<_>>().join("\n");
        Err(ListingError::Pending { message, tracer_fault: false, tests: discovery.tests, stop: None, fault: None })
    }

    fn list_collected(
        &self, runner: &RunnerConfig, root: &str,
    ) -> Result<(Discovery, Vec<Uncollected>), ListingError> {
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
        Ok((Discovery { rows, tests: listed.tests, ignored: listed.ignored }, listed.uncollected))
    }

    fn run_file(&self, cases: &[&TestCase]) -> Result<Vec<TestRun>, RunError> {
        let case = cases.first().ok_or_else(|| "empty cargo selection".to_string())?;
        let TestKind::Cargo { root, kind, target, .. } = &case.kind else {
            return Err(format!("{} is not a cargo test", case.id).into());
        };
        let names = cases.iter().map(|c| match &c.kind {
            TestKind::Cargo { root: r, kind: k, target: t, name }
                if c.runner == case.runner && r == root && k == kind && t == target => Ok(name.as_str()),
            _ => Err(format!("{} is outside the selected cargo target", c.id)),
        }).collect::<Result<Vec<_>, _>>()?;
        if kind == "doc" && names.len() != 1 { return Err("rustdoc requires an isolated example".to_string().into()); }
        let runs = self.trace(cases, &names).map_err(|e| self.bound_faults.attach_run(root, e))?;
        self.store.refusal().map_or(Ok(runs), |text| Err(RunError::Fatal(text)))
    }

    fn builds_from(&self, case: &TestCase, file: &str) -> Option<bool> {
        self.built_from(case, file)
    }

    fn chain(&self, case: &TestCase) -> Chain {
        let TestKind::Cargo { root, .. } = &case.kind else { return Chain::CannotTell };
        Chain::Rows(build_level_rows(&self.ctx, root))
    }

    fn faults_left(&self) -> Vec<MetFault> {
        self.bound_faults.drain()
    }
}
