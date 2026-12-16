//! Launch one harness with all requested exact names.
use super::*;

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
            for item in cases { known.extend(store.programs(&item.id)?); }
        }
        self.prepare(root, &known)?;
        let shared = self.access.read().unwrap_or_else(|e| e.into_inner());
        let build = build_cargo(self, root)?;
        let mut members = self.harness_graph(&build, root, kind, target)?;
        members.extend(build_level_rows(ctx, root));
        let (program, args, cwd, env) = if kind == "doc" {
            let manifest = ctx.evaluator.top().join(root).join("Cargo.toml").to_string_lossy().into_owned();
            let mut args = ["test", "--doc", "--manifest-path", &manifest, "--"].map(String::from).to_vec();
            args.extend(doctest::selector(&build.doc_names(ctx.evaluator.top(), root)?, name)?);
            (cargo(), args, ctx.evaluator.top().to_owned(), doctest::environment(&build))
        } else {
            let copy = self.outputs.lock().unwrap_or_else(|e| e.into_inner()).launch(self, &build, case, &mut rows, &mut members)?;
            let dir = ctx.evaluator.top().join(root);
            let mut env = vec![("CARGO_MANIFEST_DIR".to_string(), dir.to_string_lossy().into_owned())];
            if cases.len() > 1 { env.push(("JIN_NAMED_READS".into(), "1".into())); }
            let mut args: Vec<_> = names.iter().map(|n| n.to_string()).collect();
            args.extend(["--exact".into(), "--test-threads=1".into()]);
            (copy.to_string_lossy().into_owned(), args, dir, env)
        };
        members.sort();
        members.dedup();
        let graph = Some((cjin_rows::build_group(&format!("cargo:{root}")), members));
        let result = self.run_prepared(shared, cases, started, Command { program, cases: cases.len(), args, cwd, env, rows, graph }, known, names);
        let (run, code) = result?;
        let verdicts = cjin_outcome::cargo_file(code, &run.output, names);
        let results = if cases.len() == 1 {
            vec![run]
        } else if let Some(verdicts) = verdicts.filter(|_| run.duration_ms <= cjin_runner::TEST_DEADLINE.as_millis() as i64) {
            verdicts.into_iter().map(|(outcome, output)| TestRun {
                duration_ms: run.duration_ms / cases.len() as i64, outcome, output, why: String::new(), ..run.clone()
            }).collect()
        } else {
            // A run that did not finish, whose report is incomplete, or too slow to tell one test's time from another's:
            // only the failures libtest reported are certain, and are kept; the rest run again alone (ruling 73).
            let each = run.duration_ms / cases.len() as i64;
            let kept: Vec<Option<TestRun>> = cjin_outcome::cargo_failures(&run.output, names).into_iter()
                .map(|failed| failed.map(|(outcome, output)| TestRun { duration_ms: each, outcome, output, why: String::new(), ..run.clone() }))
                .collect();
            if kept.iter().all(Option::is_none) {
                return Err(RunError::unknown(&case.id));
            }
            return Err(RunError::Partial(kept));
        };
        // An incomplete group can still need its products for the individual retries.
        if !self.parallel.load(std::sync::atomic::Ordering::Relaxed) {
            self.outputs.lock().unwrap_or_else(|e| e.into_inner()).locks
                .retain(|_, guard| guard.last_use.as_ref() != Some(&cases.last().unwrap().id));
        }
        Ok(results)
    }

    /// The local packages harness `<kind>/<target>` of `build` (package `root`) is built from besides its own compile:
    /// those it really links and its package's build script, as its traced build reads tell (`cargo_graph` with its
    /// links; the k13 review: no other dependency of the package, and the library only when the harness links it).
    /// Without them (an untraced build, a doctest), every package the package reaches, and the library for any
    /// harness but its own.
    fn harness_graph(&self, build: &CargoBuild, root: &str, kind: &str, target: &str) -> Result<Vec<cjin_rows::Row>, String> {
        let links = build.binary(root, kind, target).ok()
            .and_then(|binary| self.outputs.lock().unwrap_or_else(|e| e.into_inner()).links(binary));
        if let Some(links) = links {
            return Ok(super::cargo_graph::cargo_graph(self, root, super::cargo_graph::Compilation::Harness, Some(&links))?.0);
        }
        let mut members = build.graph.clone();
        if kind != "unit" || build.library_target.as_deref() != Some(target) {
            members.extend(build.library.iter().cloned());
        }
        Ok(members)
    }
}
