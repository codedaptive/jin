use crate::prove::Run;
use cjin_cases::TestCase;
use cjin_launch::Launch;
use cjin_runner::RunFault;
use cjin_report::Report;
use cjin_rows::{skip, Row};
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[cfg(test)]
#[path = "run_files_tests.rs"]
mod tests;

fn durations_by_file(estimates: HashMap<(String, String), i64>) -> BTreeMap<String, i64> {
    let mut durations = BTreeMap::new();
    for ((_, file), ms) in estimates {
        let total = durations.entry(file).or_insert(0_i64);
        *total = total.saturating_add(ms);
    }
    durations
}

impl Run<'_> {
    pub(crate) fn run_files(&mut self, to_run: &[(TestCase, Vec<String>)], durations: &[Option<i64>], candidates: BTreeSet<String>,
        claims: &BTreeMap<String, Vec<Row>>, listed_files: &BTreeMap<String, String>, report: &mut Report)
        -> Result<BTreeSet<String>, RunFault> {
        use std::sync::{Mutex, PoisonError};
        use std::time::Duration;

        let world = self.world;
        let missing = self.missing;
        let (to_run, durations) = self.hold_ended(to_run, durations, report);
        let mut launch = Launch {
            roots: crate::launch_roots::launch_roots(world.config, &to_run),
            per_case: world.config.feedback.per_case.iter().cloned().collect(), candidates, left_out: self.scope.left_out.clone(),
            left_out_folders: self.scope.left_out_folders.clone(),
            kinds: cjin_cases::runner_kinds(&world.config.runners),
            watch: world.config.watch.resolve(cjin_cases::WatchCall::Prove).mode,
            ..Launch::default()
        };
        launch.durations = to_run.iter().zip(durations).filter_map(|((case, _), ms)| Some((case.id.clone(), ms?))).collect();
        if to_run.is_empty() {
            return Ok(BTreeSet::new());
        }
        let prepare_stop = |fault: &RunFault, report: &mut Report| {
            let RunFault::Stopped(kind, _) = fault else { return };
            report.pending.extend_from_slice(&to_run);
            report.remaining = report.pending.len();
            if *kind == cjin_runner::StopKind::Bound {
                report.add_bound_left(&[], to_run.iter().map(|(case, _)| case.id.clone()));
            }
        };
        for (case, _) in &to_run {
            let kind = world.config.runner(&case.runner).map_or("", |r| r.kind.as_str());
            launch.files.insert(case.id.clone(), world.runners.runner(kind).file_of(case).inspect_err(|fault| prepare_stop(fault, report))?);
        }
        launch.file_durations = durations_by_file(crate::file_estimates::file_estimates(
            &launch.roots, &launch.files, |keys| world.store.file_times_of(keys),
        )?);
        world.permit.open(&launch.durations, &launch.file_durations, &launch.files);
        if missing.unusable() {
            report.pending.extend_from_slice(&to_run);
            report.remaining = report.pending.len();
            return Ok(BTreeSet::new());
        }
        if !crate::launch_look::launch_look(world.permit, &launch, &to_run) {
            report.pending.extend_from_slice(&to_run);
            report.remaining = report.pending.len();
            report.passed_over = match cjin_runner::launch_refused() {
                Some(cjin_runner::StopKind::Bound) => false,
                Some(kind) => return Err(RunFault::Stopped(kind, cjin_runner::refused_by_stop("the next test run"))),
                None => true,
            };
            report.add_bound_left(&[], to_run.iter().map(|(case, _)| case.id.clone()));
            return Ok(BTreeSet::new());
        }
        launch.exclusive = world.runners.prepare(&to_run, self.ask.jobs.max(1))
            .map_err(|error| crate::prepare_error::prepare_error(error, report))
            .inspect_err(|fault| prepare_stop(fault, report))?;
        let (runners, config, permit) = (world.runners, world.config, world.permit);
        let ignored = self.ignored.clone();
        let bound = self.bound;
        let untraced = Mutex::new(None::<Duration>);
        let unstarted = std::sync::atomic::AtomicBool::new(false);
        let fatal_runners = Mutex::new(BTreeSet::<(String, String)>::new());
        bound.disarm();
        let outcome = launch.run(world.store, self.settlement, world.platform, &to_run, report, self.ask.jobs.max(1), permit,
            |case: &TestCase| crate::case_versions::case_versions(runners, config, case), |unit| {
            let case = unit[0];
            let runner = config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
            let claim = |run: &mut cjin_runner::TestRun, case: &TestCase| {
                let Ok(skipped) = skip(Some(&runner.kind), &run.outcome, &case.id, || Ok::<_, std::convert::Infallible>([&run.why, &run.output]));
                if skipped {
                    run.outcome = "skipped".into();
                } else if run.outcome == "fail" && ignored.contains(&case.id) {
                    run.outcome = "error".into();
                    run.why = "an ignored test failed; Jin cannot tell a failing live service from failing code".into();
                }
                run.rows.extend(claims.get(&case.id).into_iter().flatten().cloned());
                run.rows.sort();
                run.rows.dedup();
            };
            if let Some(met) = missing.unusable_at() {
                let now = std::time::Instant::now();
                permit.shut(now.checked_sub(bound.now().saturating_sub(met)).unwrap_or(now));
            }
            match runners.runner(&runner.kind).run_file(unit) {
                Ok(mut runs) => {
                    runs.iter_mut().zip(unit).for_each(|(run, case)| claim(run, case));
                    Ok(runs)
                }
                Err(mut error) => {
                    if let Some(line) = error.fatal_line().filter(|line| crate::ends_runner_only::ends_runner_only(line)) {
                        fatal_runners.lock().unwrap_or_else(PoisonError::into_inner).insert((line, case.runner.clone()));
                    }
                    if matches!(error.ending, cjin_runner::Ending::NeverStarted { stop: cjin_runner::StopKind::Bound, .. }) {
                        unstarted.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                    if let cjin_runner::Ending::Pending { tracer_fault: true, .. } = &error.ending {
                        let met = bound.now();
                        let mut first = untraced.lock().unwrap_or_else(PoisonError::into_inner);
                        *first = Some(first.unwrap_or(met).min(met));
                    }
                    if matches!(
                        error.ending,
                        cjin_runner::Ending::Fatal(_)
                            | cjin_runner::Ending::Partial
                            | cjin_runner::Ending::Bounded { .. }
                            | cjin_runner::Ending::Unfinished { .. } | cjin_runner::Ending::Pending { .. }
                    ) {
                        error.kept.iter_mut().zip(unit).for_each(|(run, case)| if let Some(run) = run { claim(run, case) });
                    }
                    Err(error)
                }
            }
        });
        if let Some(met) = untraced.into_inner().unwrap_or_else(PoisonError::into_inner) {
            report.add_slower_path(cjin_report::SlowerReason::Untraced, met);
        }
        self.proved.launched += launch.launched;
        if let (true, 0, true, Err(RunFault::Stopped(kind @ cjin_runner::StopKind::Bound, text))) =
            (unstarted.into_inner(), self.proved.launched, report.ran.is_empty(), &outcome) {
            self.listing_cut.end.get_or_insert((*kind, text.clone()));
        }
        self.proved.stopped += launch.stopped;
        self.proved.faults.extend(launch.faults);
        let taken = crate::ran_left_out::ran_left_out(report, &mut launch.read_left_out, listed_files);
        self.end_runner(outcome, launch.end.as_ref(), fatal_runners.into_inner().unwrap_or_else(PoisonError::into_inner), report)?;
        Ok(taken)
    }
}
