use super::*;
use super::libtest_run::LibtestRun;
use super::libtest_runs::libtest_runs;
use super::measured::measured;
use super::merge_runs::merge_runs;

const THREADS: &str = "--test-threads=1";

fn fixed_size(program: &str, env: &[(String, String)]) -> usize {
    measured(program.len()) + measured(THREADS.len())
        + env.iter().map(|(key, value)| measured(key.len() + 1 + value.len())).sum::<usize>()
        + std::env::vars_os().map(|(key, value)| measured(key.len() + 1 + value.len())).sum::<usize>()
}

impl Cargo<'_> {
    fn plan_runs(&self, case: &TestCase, names: &[&str], listed: Option<&[String]>, fixed: usize) -> Vec<LibtestRun> {
        let file = self.test_file(case).unwrap_or_else(|_| case.file());
        let (mut runs, line) = libtest_runs(&file, names, listed, fixed, cjin_runner::arg_max());
        if let Some(line) = line {
            let mut notes = self.notes.lock().unwrap_or_else(|e| e.into_inner());
            if !notes.contains(&line) { notes.push(line); }
        }
        for run in &mut runs { run.args.push(THREADS.into()); }
        runs
    }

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
        let (program, runs, cwd, env) = if kind == "doc" {
            let manifest = ctx.evaluator.top().join(root).join("Cargo.toml").to_string_lossy().into_owned();
            let mut args = ["test", "--doc", "--manifest-path", &manifest, "--"].map(String::from).to_vec();
            args.extend(doctest::selector(&build.doc_names(ctx.evaluator.top(), root)?, name)?);
            (cargo(), vec![LibtestRun { cases: 0..1, args }], ctx.evaluator.top().to_owned(), doctest::environment(&build))
        } else {
            let copy = self.outputs.lock().unwrap_or_else(|e| e.into_inner()).launch(self, &build, case, &mut rows, &mut members)?;
            let dir = ctx.evaluator.top().join(root);
            let mut env = vec![("CARGO_MANIFEST_DIR".to_string(), dir.to_string_lossy().into_owned())];
            if cases.len() > 1 { env.push(("JIN_NAMED_READS".into(), "1".into())); }
            let listed = (names.len() > cjin_runner::NAMES_PER_LIST)
                .then(|| super::cargo_list::cargo_list(&copy, &dir).ok())
                .flatten()
                .map(|listed| listed.into_iter().map(|(name, _)| name).collect::<Vec<_>>());
            let program = copy.to_string_lossy().into_owned();
            let runs = self.plan_runs(case, names, listed.as_deref(), fixed_size(&program, &env));
            (program, runs, dir, env)
        };
        members.sort();
        members.dedup();
        let graph = Some((cjin_rows::build_group(&format!("cargo:{root}")), members));
        let quiet = (kind != "doc").then_some(cjin_runner::TEST_DEADLINE);
        let grace = std::time::Duration::ZERO;
        let mut runs = runs.into_iter();
        let results = if runs.len() == 1 {
            let args = runs.next().ok_or_else(|| "empty cargo selection".to_string())?.args;
            let command = Command { program, cases: cases.len(), args, cwd, env, rows, graph, quiet, grace };
            self.run_part(shared, cases, started, command, known, names)?
        } else {
            let mut parts = Vec::new();
            let mut first = Some(shared);
            for LibtestRun { cases: range, args } in runs {
                let guard = first.take().unwrap_or_else(|| self.access.read().unwrap_or_else(|e| e.into_inner()));
                let command = Command {
                    program: program.clone(), cases: range.len(), args, cwd: cwd.clone(), env: env.clone(),
                    rows: rows.clone(), graph: graph.clone(), quiet, grace,
                };
                let result = self.run_part(guard, &cases[range.clone()], started, command, known.clone(), &names[range.clone()]);
                let failed = result.is_err();
                parts.push((range, result));
                if failed { break; }
            }
            merge_runs(cases.len(), parts)?
        };
        if !self.parallel.load(std::sync::atomic::Ordering::Relaxed) {
            self.outputs.lock().unwrap_or_else(|e| e.into_inner()).locks
                .retain(|_, guard| guard.last_use.as_ref() != Some(&cases[cases.len() - 1].id));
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
