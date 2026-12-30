use super::*;
use super::libtest_run::LibtestRun;
use cjin_runner::before_start;

impl Cargo<'_> {
    pub(super) fn trace(&self, cases: &[&TestCase], names: &[&str]) -> Result<Vec<TestRun>, RunError> {
        let case = cases[0];
        let TestKind::Cargo { root, kind, target, name } = &case.kind else {
            return Err(format!("{} is not a cargo test", case.id).into());
        };
        let ctx = &self.ctx;
        let taken = std::time::SystemTime::now();
        ctx.evaluator.forget();
        let before = self.before_rows(case)?;
        let modes = before.iter().filter(|row| row.kind == WT)
            .filter_map(|row| {
                cjin_execution::read_written(&ctx.evaluator.top().join(&row.name)).map(|written| (row.name.clone(), written.mode))
            })
            .collect();
        let started = begin(ctx);
        ctx.config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
        let mut rows = Vec::new();
        let mut known = BTreeSet::new();
        if let Some(store) = self.reads {
            for item in cases { known.extend(self.store.programs(store, &item.id)); }
        }
        let mut records = cjin_runner::BuildRecords::default();
        self.prepare(root, &known, &mut records).map_err(before_start)?;
        let build = self.build_with_dep_info(root, "build-timeout", Some(&mut records)).map_err(before_start)?;
        let shared = self.access.read().unwrap_or_else(|e| e.into_inner());
        if kind == "doc" {
            let mut outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
            if build.unknown.is_some() {
                outputs.unknown.insert(case.id.clone(), format!("{root}/doc/{target}"));
            } else {
                outputs.unknown.remove(&case.id);
            }
        }
        let mut members = self.harness_graph(&build, root, kind, target).map_err(before_start)?;
        members.extend(build_level_rows(ctx, root));
        let (program, runs, cwd, env, missing) = if kind == "doc" {
            let manifest = ctx.evaluator.top().join(root).join("Cargo.toml").to_string_lossy().into_owned();
            let mut args = ["test", "--doc", "--manifest-path", &manifest].map(String::from).to_vec();
            if self.locked(&build.workspace) {
                args.push("--locked".into());
            }
            args.push("--".into());
            args.extend(doctest::selector(&build.doc_names(self, root).map_err(before_start)?, name)?);
            (cargo(), vec![LibtestRun { cases: 0..1, args }], ctx.evaluator.top().to_owned(),
                doctest::environment(self, &build).map_err(before_start)?, None)
        } else {
            let copy = self.outputs.lock().unwrap_or_else(|e| e.into_inner())
                .launch(self, &build, case, &mut rows, &mut members).map_err(before_start)?;
            let dir = ctx.evaluator.top().join(root);
            let mut env = vec![("CARGO_MANIFEST_DIR".to_string(), dir.to_string_lossy().into_owned())];
            env.extend(toolchain_env(cfg!(windows), |key| std::env::var(key).ok()));
            if cases.len() > 1 { env.push(("JIN_NAMED_READS".into(), "1".into())); }
            let mut listed = None;
            if names.len() > cjin_runner::NAMES_PER_LIST {
                match super::cargo_list::cargo_list(&copy, &dir, &self.bound_faults, root) {
                    Ok(names) => listed = names.ok(),
                    Err(cjin_runner::StepFault::Run(cjin_runner::RunFault::Failed(_))) => {}
                    Err(stop) => return Err(before_start(stop)),
                }
            }
            let missing = Some((copy.clone(), build.binary(root, kind, target).map_err(before_start)?.to_path_buf()));
            let program = copy.into_os_string();
            let runs = self.plan_runs(case, names, listed.as_deref(), &program, &env).map_err(before_start)?;
            (program, runs, dir, env, missing)
        };
        self.mark_outside(&case.id, &known);
        super::mark_absent_members::mark_absent_members(&mut members, &build.untracked, |name| {
            super::member_state::member_state(ctx.evaluator, ctx.tracked, name)
        });
        members.sort();
        members.dedup();
        let graph = Some((cjin_rows::build_group(&format!("cargo:{root}")), members));
        let LibtestRun { cases: range, args } = runs.into_iter().next().ok_or_else(|| "empty cargo selection".to_string())?;
        let command = Command {
            program, tool_run: false, cases: range.len(), args, cwd, env, rows, graph, grace: std::time::Duration::ZERO,
            ids: cases[range.clone()].iter().map(|c| c.id.clone()).collect(),
            file: self.test_file(cases[range.start]).map_err(before_start)?,
            untracked: build.untracked.into_iter().collect(),
            rewrites: Some(cjin_execution::Rewrites {
                before: cjin_rows::BeforeRun::new(&before, taken),
                modes,
                made: super::made_since::made_since(&self.made.lock().unwrap_or_else(|e| e.into_inner()), started),
                locks: self.own_locks.lock().unwrap_or_else(|e| e.into_inner()).clone(),
                stamp: Box::new(cjin_execution::read_written),
            }),
        };
        ctx.permit.start(&cases[range.clone()])?;
        let prebuilt = self.store.take_prebuilt(root, &known);
        let results = self.run_part(shared, &cases[range.clone()], started, command, (&known, &mut records), &names[range.clone()])
            .map_err(|error| match missing {
                Some((copy, binary)) if tool_missing(&error) && !copy.exists() => {
                    super::artifacts::Artifacts::build_output_missing(&binary, &build.target_dir)
                }
                _ => error,
            });
        let results = super::attach_build_records::attach_build_records(results, prebuilt, records)?;
        if range.end == cases.len() && !self.parallel.load(std::sync::atomic::Ordering::Relaxed) {
            self.outputs.lock().unwrap_or_else(|e| e.into_inner()).locks
                .retain(|_, last_use| last_use.as_ref() != Some(&cases[cases.len() - 1].id));
        }
        Ok(results)
    }
}

fn tool_missing(error: &RunError) -> bool {
    matches!(error.ending, cjin_runner::Ending::Fatal(_))
        && error.faults.first().is_some_and(|met| met.fault.reason == "tool-missing")
}

#[cfg(test)]
#[path = "file_tests.rs"]
mod tests;
