use crate::prove::Run;
use crate::stored::Stored;
use cjin_cases::TestCase;
use cjin_launch::Launch;
use cjin_report::Report;
use cjin_rows::skip;
use std::collections::BTreeMap;

impl Run<'_> {
    pub(crate) fn run_files(&mut self, stored: &Stored, ids: &BTreeMap<String, Vec<String>>,
        report: &mut Report) -> Result<Vec<(TestCase, String)>, String> {
        report.findings.extend(stored.foreign.iter().cloned());
        report.left_out.extend(stored.left_out.iter().map(|(case, path)| (case.id.clone(), path.clone())));
        let Stored { to_run, estimates: durations, claims, .. } = stored;
        let world = self.world;
        let mut launch = Launch {
            per_case: world.config.feedback.per_case.iter().cloned().collect(), candidates: stored.candidates.clone(), left_out: self.scope.left_out.clone(),
            left_out_folders: self.scope.left_out_folders.clone(),
            ..Launch::default()
        };
        launch.durations = to_run.iter().zip(durations).filter_map(|((case, _), ms)| Some((case.id.clone(), (*ms)?))).collect();
        if to_run.is_empty() {
            return Ok(Vec::new());
        }
        if !(world.fits)(launch.least_need(to_run)) {
            report.pending.extend_from_slice(to_run);
            report.remaining = report.pending.len();
            return Ok(Vec::new());
        }
        launch.exclusive = world.runners.prepare(to_run, self.ask.jobs.max(1))?;
        for (case, _) in to_run {
            let kind = world.config.runner(&case.runner).map_or("", |r| r.kind.as_str());
            launch.files.insert(case.id.clone(), world.runners.runner(kind).file_of(case)?);
        }
        let (runners, config, ready) = (world.runners, world.config, world.ready);
        let ignored = self.ignored.clone();
        let outcome = launch.run(world.store, world.platform, to_run, report, self.ask.jobs.max(1), ready, |unit| {
            let case = unit[0];
            let runner = config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
            let claim = |run: &mut cjin_runner::TestRun, case: &TestCase| {
                let Ok(skipped) = skip(&run.outcome, || Ok::<_, std::convert::Infallible>([&run.why, &run.output]));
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
                Err(cjin_runner::RunError::Gone { .. }) if !ids.contains_key(&case.id) => {
                    Err(cjin_runner::RunError::unknown(&case.id))
                }
                Err(mut error) => {
                    if let cjin_runner::RunError::Partial(kept) | cjin_runner::RunError::Bounded { kept, .. } = &mut error {
                        kept.iter_mut().zip(unit).for_each(|(run, case)| if let Some(run) = run { claim(run, case) });
                    }
                    Err(error)
                }
            }
        });
        self.proved.launched += launch.launched;
        self.proved.stopped += launch.stopped;
        self.proved.faults.extend(launch.faults);
        outcome.map(|()| launch.read_left_out)
    }
}
