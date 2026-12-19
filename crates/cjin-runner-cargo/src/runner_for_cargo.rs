use super::{artifacts, build_cargo, build_level_rows, cargo_list::cargo_list, rows_from_dep_info, Cargo, RunError, TestCase, TestKind, TestRun, WT};
use cjin_cases::RunnerConfig;
use cjin_runner::{Discovery, ListingError, Runner};
use std::collections::{BTreeMap, BTreeSet};

impl Runner for Cargo<'_> {
    fn file_of(&self, case: &TestCase) -> Result<String, String> {
        self.test_file(case)
    }

    fn is_test_module(&self, file: &str) -> bool {
        Cargo::is_test_module(self, file)
    }

    fn list(&self, runner: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let ctx = &self.ctx;
        let build = build_cargo(self, root)?;
        let mut tests = Vec::new();
        let pending = |message, tests| ListingError::Pending { message, tracer_fault: true, tests };
        if let Some(why) = &build.unknown {
            return Err(pending(why.clone(), Vec::new()));
        }
        let mut ignored = Vec::new();
        let mut rows = build.graph.clone();
        rows.extend(build.library.iter().cloned());
        let mut compiled: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (target, binary) in &build.binaries {
            rows.extend(self.outputs.lock().unwrap_or_else(|e| e.into_inner()).harness(self, binary)?
                .ok_or_else(|| pending(artifacts::Artifacts::missing_harness(binary), tests.clone()))?);
            let names = cargo_list(binary, &ctx.evaluator.top().join(root)).map_err(|e| pending(e, tests.clone()))?;
            for (name, skip) in names {
                let id = format!("{}:{root}/{target}::{name}", runner.name);
                if skip {
                    ignored.push(id)
                } else {
                    tests.push(id)
                }
            }
            let info = binary.with_extension("d");
            let Some(read) = rows_from_dep_info(&info, &build.workspace, &build.target_dir, ctx.evaluator)? else {
                return Err(pending(format!("{}: the dep-info Cargo wrote for {root}/{target} is gone, so what it was built from is unknown. Prove again when no other cargo is building in {}.",
                    info.display(), build.target_dir.display()), tests.clone()));
            };
            let files: BTreeSet<String> = read.iter().filter(|r| r.kind == WT).map(|r| r.name.clone()).collect();
            if let Some(normal) = build.normal.get(target) {
                self.modules.lock().unwrap_or_else(|e| e.into_inner())
                    .extend(files.iter().filter(|f| f.ends_with(".rs") && !normal.contains(*f)).cloned());
            }
            compiled.insert(target.clone(), files);
            rows.extend(read);
        }
        if build.has_lib && !self.listing_only {
            let names = build.doc_names(ctx.evaluator.top(), root).map_err(|e| pending(e, tests.clone()))?;
            tests.extend(names.iter().map(|name| format!("{}:{root}/doc/lib::{name}", runner.name)));
        }
        self.place(runner, &tests, &compiled).map_err(|e| pending(e, Vec::new()))?;
        rows.extend(build_level_rows(ctx, root));
        rows.extend(ctx.evaluator.list_rows(root));
        if let Some((_, files)) = &build.untracked {
            rows.extend(files.iter().map(|file| ctx.evaluator.now(WT, file)));
        } else {
            self.keep_places(root, &tests, &rows).map_err(|e| pending(e, Vec::new()))?;
        }
        Ok(Discovery { rows, tests, ignored })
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
        self.trace(cases, &names)
    }
}
