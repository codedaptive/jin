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
        if let Some(why) = &build.unknown {
            return Err(RunError::Pending {
                message: why.clone(), fault: Some(why.clone()), tracer_fault: false, tree_changed: false, retry_on_change: None,
            });
        }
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
            let listed = (names.len() > cjin_runner::NAMES_PER_LIST)
                .then(|| super::cargo_list::cargo_list(&copy, &dir).ok())
                .flatten()
                .map(|listed| listed.into_iter().map(|(name, _)| name).collect::<Vec<_>>());
            let mut args = super::libtest_args::libtest_args(names, listed.as_deref());
            args.push("--test-threads=1".into());
            (copy.to_string_lossy().into_owned(), args, dir, env)
        };
        members.sort();
        members.dedup();
        let graph = Some((cjin_rows::build_group(&format!("cargo:{root}")), members));
        let quiet = (kind != "doc").then_some(cjin_runner::TEST_DEADLINE);
        let command = Command { program, cases: cases.len(), args, cwd, env, rows, graph, quiet, grace: std::time::Duration::ZERO };
        let (run, code, stop) = self.run_prepared(shared, cases, started, command, known, names)?;
        let verdicts = cjin_outcome::cargo_file(code, &run.output, names);
        let results = if cases.len() == 1 {
            vec![run]
        } else if let Some(verdicts) = verdicts {
            verdicts.into_iter().map(|(outcome, output)| TestRun {
                duration_ms: run.duration_ms / cases.len() as i64, outcome, output, why: String::new(), ..run.clone()
            }).collect()
        } else {
            return Err(unfinished(&run, stop, cases, names));
        };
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

/// What a run of several of `cases` (by their names `names`) that did not end as a whole keeps (rulings 73, 88 and 91):
/// stopped by the bound or by its quiet window (`stop`), every test libtest reported ending, the bound leaving the
/// rest to the next call and the quiet window making the test then running its error; otherwise only the failures it
/// reported. The tests with nothing kept run again alone.
fn unfinished(run: &TestRun, stop: Option<cjin_execution::Stop>, cases: &[&TestCase], names: &[&str]) -> RunError {
    let (ended, running) = match stop {
        Some(_) => cjin_outcome::cargo_finished(&run.output, names),
        None => (cjin_outcome::cargo_failures(&run.output, names), None),
    };
    let limit = cjin_runner::TEST_DEADLINE;
    let quiet = stop == Some(cjin_execution::Stop::Quiet) && running.is_some();
    let (spent, share) = match quiet {
        true => (run.duration_ms - limit.as_millis() as i64, ended.iter().flatten().count()),
        false => (run.duration_ms, ended.iter().flatten().count() + usize::from(running.is_some())),
    };
    let each = spent.max(0) / share.max(1) as i64;
    let mut kept: Vec<Option<TestRun>> = ended.into_iter()
        .map(|ended| ended.map(|(outcome, output)| TestRun { duration_ms: each, outcome, output, why: String::new(), ..run.clone() }))
        .collect();
    if stop == Some(cjin_execution::Stop::Bound) {
        return RunError::Bounded { message: run.why.clone(), kept };
    }
    if let (true, Some(at)) = (quiet, running) {
        let why = format!("it ran past the {} s limit on one test and was stopped: the test is slow. Make it faster, or split it.", limit.as_secs());
        let output = format!("{}\n{why}", run.output.trim_end());
        kept[at] = Some(TestRun { outcome: "error".into(), duration_ms: limit.as_millis() as i64, why, output, ..run.clone() });
    }
    if kept.iter().all(Option::is_none) {
        return RunError::unknown(&cases[0].id);
    }
    RunError::Partial(kept)
}
