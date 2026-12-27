use crate::prove::Run;
use cjin_cases::TestCase;
use cjin_launch::{Launch, Ready};
use cjin_runner::RunFault;
use cjin_report::Report;
use cjin_rows::{skip, Row};
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn run_files(&mut self, to_run: &[(TestCase, Vec<String>)], durations: &[Option<i64>], candidates: BTreeSet<String>,
        claims: &BTreeMap<String, Vec<Row>>, report: &mut Report) -> Result<Vec<(TestCase, String)>, RunFault> {
        use std::sync::{Mutex, PoisonError};
        use std::time::Duration;

        let world = self.world;
        let mut launch = Launch {
            per_case: world.config.feedback.per_case.iter().cloned().collect(), candidates, left_out: self.scope.left_out.clone(),
            left_out_folders: self.scope.left_out_folders.clone(),
            kinds: cjin_cases::runner_kinds(&world.config.runners),
            ..Launch::default()
        };
        launch.durations = to_run.iter().zip(durations).filter_map(|((case, _), ms)| Some((case.id.clone(), (*ms)?))).collect();
        if to_run.is_empty() {
            return Ok(Vec::new());
        }
        let refused = if self.proved.launched == 0 {
            cjin_runner::launch_refused().is_some()
        } else {
            !(world.fits)(launch.least_need(to_run))
        };
        if refused {
            report.pending.extend_from_slice(to_run);
            report.remaining = report.pending.len();
            report.passed_over = match cjin_runner::launch_refused() {
                Some(cjin_runner::StopKind::Bound) => false,
                Some(kind) => return Err(RunFault::Stopped(kind, cjin_runner::refused_by_stop("the next test run"))),
                None => true,
            };
            report.add_bound_left(&[], to_run.iter().map(|(case, _)| case.id.clone()));
            return Ok(Vec::new());
        }
        let prepared = world.runners.prepare(to_run, self.ask.jobs.max(1))
            .map_err(|error| crate::prepare_error::prepare_error(error, report));
        let mut prepare_stop = |fault: &RunFault| {
            let RunFault::Stopped(kind, _) = fault else { return };
            report.pending.extend_from_slice(to_run);
            report.remaining = report.pending.len();
            if *kind == cjin_runner::StopKind::Bound {
                report.add_bound_left(&[], to_run.iter().map(|(case, _)| case.id.clone()));
            }
        };
        launch.exclusive = prepared.inspect_err(&mut prepare_stop)?;
        for (case, _) in to_run {
            let kind = world.config.runner(&case.runner).map_or("", |r| r.kind.as_str());
            launch.files.insert(case.id.clone(), world.runners.runner(kind).file_of(case).inspect_err(&mut prepare_stop)?);
        }
        let (runners, config, ready) = (world.runners, world.config, world.ready);
        let ignored = self.ignored.clone();
        let bound = self.bound;
        let untraced = Mutex::new(None::<Duration>);
        let unstarted = std::sync::atomic::AtomicBool::new(false);
        let outcome = launch.run(world.store, world.platform, to_run, report, self.ask.jobs.max(1),
            |need| if ready(need) { Ready::Yes } else { Ready::No },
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
            match runners.runner(&runner.kind).run_file(unit) {
                Ok(mut runs) => {
                    runs.iter_mut().zip(unit).for_each(|(run, case)| claim(run, case));
                    Ok(runs)
                }
                Err(mut error) => {
                    if matches!(error, cjin_runner::RunError::NeverStarted { stop: cjin_runner::StopKind::Bound, .. }) {
                        unstarted.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                    if let cjin_runner::RunError::Pending { tracer_fault: true, .. } = &error {
                        let met = bound.now();
                        let mut first = untraced.lock().unwrap_or_else(PoisonError::into_inner);
                        *first = Some(first.unwrap_or(met).min(met));
                    }
                    if let cjin_runner::RunError::Partial(kept)
                        | cjin_runner::RunError::Bounded { kept, .. }
                        | cjin_runner::RunError::Unfinished { kept, .. } = &mut error {
                        kept.iter_mut().zip(unit).for_each(|(run, case)| if let Some(run) = run { claim(run, case) });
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
        outcome.map(|()| launch.read_left_out)
    }
}
