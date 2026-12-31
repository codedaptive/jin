use super::*;
use super::libtest_run::LibtestRun;

impl Cargo<'_> {
    pub(super) fn trace(&self, cases: &[&TestCase], names: &[&str]) -> Result<Vec<TestRun>, RunError> {
        let case = cases[0];
        let ctx = &self.ctx;
        let started = begin(ctx);
        let TestKind::Cargo { root, kind, target, name } = &case.kind else {
            return Err(format!("{} is not a cargo test", case.id).into());
        };
        ctx.config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
        let mut rows = Vec::new();
        let mut known = BTreeSet::new();
        if let Some(store) = self.reads {
            for item in cases { known.extend(self.store.programs(store, &item.id)); }
        }
        self.prepare(root, &known)?;
        let build = self.build_with_dep_info(root, "build-timeout", None)?;
        let doc = if kind == "doc" {
            Some(self.doc_build(root, &build, "build-timeout", None)?)
        } else {
            None
        };
        let shared = self.access.read().unwrap_or_else(|e| e.into_inner());
        if let Some(doc) = &doc {
            let mut outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
            if doc.unknown || build.unknown.is_some() {
                outputs.unknown.insert(case.id.clone(), format!("{root}/doc/{target}"));
            } else {
                outputs.unknown.remove(&case.id);
            }
        }
        let mut members = self.harness_graph(&build, root, kind, target, None)?;
        members.extend(build_level_rows(ctx, root));
        let (program, runs, cwd, env) = if let Some(DocBuild { env, names: doc_names, package, .. }) = doc {
            let manifest = ctx.evaluator.top().join(root).join("Cargo.toml").to_string_lossy().into_owned();
            let mut args = ["test", "--doc", "--manifest-path", &manifest, "-p", &package].map(String::from).to_vec();
            if self.locked(&build.workspace) {
                args.push("--locked".into());
            }
            args.push("--".into());
            args.extend(doctest::selector(&doc_names, name)?);
            (cargo(), vec![LibtestRun { cases: 0..1, args }], ctx.evaluator.top().to_owned(), env)
        } else {
            let copy = self.outputs.lock().unwrap_or_else(|e| e.into_inner()).launch(self, &build, case, &mut rows, &mut members)?;
            let dir = ctx.evaluator.top().join(root);
            let mut env = vec![("CARGO_MANIFEST_DIR".to_string(), dir.to_string_lossy().into_owned())];
            if cases.len() > 1 { env.push(("JIN_NAMED_READS".into(), "1".into())); }
            let listed = (names.len() > cjin_runner::NAMES_PER_LIST)
                .then(|| super::cargo_list::cargo_list(&copy, &dir, None).ok().and_then(Result::ok))
                .flatten();
            let program = copy.to_string_lossy().into_owned();
            let runs = self.plan_runs(case, names, listed.as_deref(), &program, &env);
            (program, runs, dir, env)
        };
        self.mark_outside(&case.id, &known);
        super::mark_absent_members::mark_absent_members(&mut members, &build.untracked, |name| {
            let path = ctx.evaluator.top().join(name);
            !ctx.evaluator.declared_outside(&path) && super::absent_untracked::absent_untracked(ctx.evaluator, ctx.tracked, &path)
        });
        members.sort();
        members.dedup();
        let graph = Some((cjin_rows::build_group(&format!("cargo:{root}")), members));
        let quiet = (kind != "doc").then_some(cjin_runner::test_deadline());
        let grace = std::time::Duration::ZERO;
        let LibtestRun { cases: range, args } = runs.into_iter().next().ok_or_else(|| "empty cargo selection".to_string())?;
        let command = Command {
            tests: cases[range.clone()].iter().map(|c| c.id.clone()).collect(),
            program, cases: range.len(), args, cwd, env, rows, graph, quiet, grace,
            untracked: build.untracked.into_iter().collect(),
        };
        let results = self.run_part(shared, &cases[range.clone()], started, command, known, &names[range.clone()])?;
        if kind == "doc" {
            let fault = super::lock_stale::lock_stale(results[0].output.clone());
            if fault != results[0].output {
                return Err(fault.into());
            }
        }
        if range.end == cases.len() && !self.parallel.load(std::sync::atomic::Ordering::Relaxed) {
            self.outputs.lock().unwrap_or_else(|e| e.into_inner()).locks
                .retain(|_, guard| guard.last_use.as_ref() != Some(&cases[cases.len() - 1].id));
        }
        Ok(results)
    }
}
