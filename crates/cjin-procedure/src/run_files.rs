use crate::prove::Run;
use cjin_cases::TestCase;
use cjin_launch::Launch;
use cjin_report::Report;
use cjin_rows::{skip, Row};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, PoisonError};

impl Run<'_> {
    pub(crate) fn run_files(&mut self, to_run: &[(TestCase, Vec<String>)], durations: &[Option<i64>], candidates: BTreeSet<String>,
        claims: &BTreeMap<String, Vec<Row>>, mut holding: BTreeMap<String, Vec<String>>, report: &mut Report,
    ) -> Result<Vec<(TestCase, String)>, String> {
        let world = self.world;
        let mut launch = Launch {
            holding: to_run.iter().filter_map(|(case, _)| holding.remove_entry(&case.id)).collect(),
            per_case: world.config.feedback.per_case.iter().cloned().collect(), candidates, left_out: self.scope.left_out.clone(),
            left_out_folders: self.scope.left_out_folders.clone(), replacing: self.scope.full,
            saved: crate::saved_ids::saved_ids(report),
            first: if self.scope.no_ting { crate::changed_tests::changed_tests(&self.scope, to_run, &self.files_of()) } else { BTreeSet::new() },
            ..Launch::default()
        };
        launch.durations = to_run.iter().zip(durations).filter_map(|((case, _), ms)| Some((case.id.clone(), (*ms)?))).collect();
        if !(world.fits)(launch.least_need(to_run)) {
            report.pending.extend_from_slice(to_run);
            return Ok(Vec::new());
        }
        launch.exclusive = world.runners.prepare(to_run, self.ask.jobs.max(1))?;
        for (case, _) in to_run {
            let kind = world.config.runner(&case.runner).map_or("", |r| r.kind.as_str());
            launch.files.insert(case.id.clone(), world.runners.runner(kind).file_of(case)?);
        }
        let (runners, config, ready) = (world.runners, world.config, world.ready);
        let ignored = self.ignored.clone();
        let gone = Mutex::new(BTreeSet::new());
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
                Err(error @ cjin_runner::RunError::Gone { .. }) => {
                    gone.lock().unwrap_or_else(PoisonError::into_inner).insert(case.id.clone());
                    Err(error)
                }
                Err(mut error) => {
                    if let cjin_runner::RunError::Partial(kept) | cjin_runner::RunError::Bounded { kept, .. } = &mut error {
                        kept.iter_mut().zip(unit).for_each(|(run, case)| if let Some(run) = run { claim(run, case) });
                    }
                    Err(error)
                }
            }
        });
        self.gone.extend(gone.into_inner().unwrap_or_else(PoisonError::into_inner));
        self.proved.launched += launch.launched;
        self.proved.stopped += launch.stopped;
        self.proved.faults.extend(launch.faults);
        outcome.map(|()| launch.read_left_out)
    }
}
