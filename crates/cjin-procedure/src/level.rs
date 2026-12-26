use crate::cases::FileKind;
use crate::prove::{Decision, Run};
use crate::refused_receipt::refused_receipt;
use cjin_rows::skip;
use crate::select::Selection;
use crate::outside_reads::outside_reads;
use crate::judged::Judged;
use crate::write::{write, Held};
use cjin_launch::Launch;
use cjin_cases::TestCase;
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_rows::{Row, WT};
use cjin_store::HeldTest;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) enum Step {
    Holds(String),
    Blocked(String),
}

fn not_kept(level: &str, id: &str, reason: &str) -> Step {
    Step::Blocked(format!("{level} has no receipt in {id}: {}{reason}", cjin_cases::STORE_NOT_READY_NOT_KEPT))
}

impl Run<'_> {
    pub(crate) fn level(&mut self, id: &str, level: &str, children: Vec<String>, report: &mut Report) -> Result<Step, String> {
        let key = (id.to_string(), level.to_string());
        let uncovered = || Step::Blocked(format!("{level} did not hold in {id} (a changed file in it no runner covers)"));
        let listing_block = |source: &str| Step::Blocked(format!("{level} did not hold in {id} (the listing of {source} failed)"));
        let picked = match self.decided.get(&key) {
            Some(Decision::Holds { receipt, .. }) => return Ok(match self.blocked_nodes.get(id) {
                Some(source) => listing_block(source),
                None if self.uncovered.as_ref().is_some_and(|nodes| nodes.contains(id)) => uncovered(),
                None => Step::Holds(receipt.clone()),
            }),
            Some(Decision::Picked(picked)) => picked.clone(),
            None => return Ok(Step::Blocked(format!("{level} was not decided in {id}"))),
        };
        let world = self.world;
        let stored = match self.prepared.remove(&key) {
            Some(stored) => stored,
            None => self.prepare(id, level, &picked, report)?,
        };
        let changed = self.scope.changed.get(&key).cloned().unwrap_or_default();
        let files: BTreeMap<String, String> = self.files_of().into_iter().map(|(t, f)| (t.to_string(), f.to_string())).collect();
        let (ran, pending, refusal) = (report.ran.len(), report.pending.len(), report.refusal.clone());
        report.findings.extend(stored.foreign.iter().cloned());
        for line in stored.unread.iter().filter(|_| !self.missing.unusable()).map(crate::unread_line::unread_line) {
            if !report.findings.contains(&line) {
                report.findings.push(line);
            }
        }
        report.left_out.extend(stored.left_out.iter().map(|(case, path)| (case.id.clone(), path.clone())));
        let answered_before = report.answered.len();
        report.answered.extend(stored.answered.iter().chain(&stored.spared).cloned());
        if self.proved.launched == 0 {
            crate::store_ready::store_ready(self.missing)?;
        }
        let read = self.run_files(&stored.to_run, &stored.estimates, stored.candidates.clone(), &stored.claims, report);
        report.first_stop(answered_before, ran);
        let read = read?;
        let taken = crate::ran_left_out::ran_left_out(report, &read, &files);
        if id != ROOT {
            for ran in &report.ran[ran..] {
                if files.get(&ran.case.id).is_some_and(|file| self.scope.undeclared.contains(file)) {
                    continue;
                }
                let read: BTreeSet<String> = ran.reads.iter()
                    .filter(|r| r.kind == WT && !crate::scope::within(&self.scope.node(id).paths, &r.name))
                    .map(|r| r.name.clone()).collect();
                report.findings.extend(outside_reads(&self.scope, level, &ran.case.id, &read));
            }
        }
        let mut results: Vec<HeldTest> = stored.answered.iter()
            .map(|(c, a)| HeldTest { test: c.id.clone(), result: a.result_id.clone(), outcome: a.outcome.clone() }).collect();
        results.extend(report.ran[ran..].iter().map(|r| HeldTest { test: r.case.id.clone(), result: r.result_id.clone(), outcome: r.outcome.clone() }));
        if id == ROOT {
            results.extend(crate::undeclared_results::undeclared_results(&self.scope, level, &files, &report.ran, &report.answered));
        }
        let failed = results.iter().filter(|t| !matches!(t.outcome.as_str(), "pass" | "skipped")).count();
        let left = report.pending.len() - pending;
        let unknown = |refusal: &Option<String>| refusal.iter().flat_map(|r| r.lines()).filter(|l| l.starts_with("unknown test ")).count();
        let silent = unknown(&report.refusal).saturating_sub(unknown(&refusal));
        let unlisted = self.unlisted_in(id);
        if failed > 0 || left > 0 || unlisted > 0 || report.refusal != refusal {
            let mut why = Vec::new();
            if unlisted > 0 { why.push(format!("{unlisted} could not be listed")); }
            if failed > 0 { why.push(format!("{failed} did not pass")); }
            if silent > 0 { why.push(format!("{silent} got no result from the runner, an error and never a pass")); }
            if left > silent { why.push(format!("{} left to run; prove again", left - silent)); }
            if report.refusal != refusal { why.push("a test was refused".to_string()); }
            return Ok(Step::Blocked(format!("{level} did not hold in {id} ({})", why.join(", "))));
        }
        if let Some((test, _)) = report.left_out.iter().find(|(test, _)| picked.failure_holds.contains_key(test)) {
            return Ok(Step::Blocked(format!("{level} did not hold in {id} ({test} was left out)")));
        }
        if self.uncovered.as_ref().is_some_and(|nodes| nodes.contains(id)) {
            return Ok(uncovered());
        }
        if let Some(source) = self.blocked_nodes.get(id) {
            return Ok(listing_block(source));
        }
        if self.no_receipt.contains(&key) || !stored.left_out.is_empty() || !taken.is_empty() {
            return Ok(Step::Blocked(format!("{level} has no receipt in {id}: this folder does not hold the inputs of tests it left out")));
        }
        if let Some(reason) = self.missing.unusable_reason() {
            return Ok(not_kept(level, id, &reason));
        }
        let mut dropped = stored.dropped;
        let skipped = results.iter().filter(|t| t.outcome == "skipped").count();
        dropped.extend(results.iter().filter(|t| t.outcome == "skipped").map(|t| t.test.clone()));
        results.retain(|t| t.outcome == "pass" && !self.ignored.contains(&t.test));
        let mut rows: Vec<Row> = stored.rows.into_iter().flat_map(|(_, rows)| rows).collect();
        rows.extend(report.ran[ran..].iter().flat_map(|r| r.rows.iter().cloned()));
        let whole = picked.files.keys().cloned().collect();
        let (left_out, left_files) = self.left_out(id);
        let held = Held { ignored: self.ignored.clone(), results, dropped, whole, rows, children,
            untold: self.listed.values().flatten().filter(|l| l.kind == FileKind::Untold).map(|l| l.case.id.clone()).collect(),
            full: picked.all.is_some() && left_out + skipped == 0, left_out: left_out + skipped };
        match write(self, id, level, &changed, held, &files)? {
            Ok(rid) if rid.is_empty() => Ok(self.missing.unusable_reason().map_or(Step::Holds(rid), |reason| not_kept(level, id, &reason))),
            Ok(rid) => {
                let receipt = world.store.receipt(&rid).map_err(|e| format!("4:{e}"))?;
                let count = receipt.as_ref().map_or(0, |r| r.tests.len());
                if left_out > 0 {
                    report.findings.push(format!(
                        "{id} {level}: {left_out} listed tests in {left_files} files were left out: they declare no level and have no level to run at, \
                         so its receipt stands only for the tests it holds (partial)."
                    ));
                }
                if count == 0 {
                    report.findings.push(format!("{id} {level} holds with no test: none ran here and none holds a result; receipt {} written.", &rid[..12]));
                } else {
                    report.findings.push(format!("{id} {level} holds; receipt {} written ({count} tests).", &rid[..12]));
                }
                Ok(Step::Holds(rid))
            }
            Err(why) => Ok(refused_receipt(report, id, level, &why)),
        }
    }

    fn left_out(&self, id: &str) -> (usize, usize) {
        let mut tests = BTreeSet::new();
        let mut files = BTreeSet::new();
        let inside = crate::place_cover::place_cover(id, &self.scope.node(id).paths);
        for listed in self.listed.values().flatten().filter(|l| {
            matches!(l.kind, FileKind::Undeclared | FileKind::Untold)
                && cjin_nodes::undeclared_levels(&self.scope.tree, self.scope.zone_of(&l.file).as_deref()).is_empty()
        }) {
            if inside(&listed.file) {
                tests.insert(&listed.case.id);
                files.insert(&listed.file);
            }
        }
        (tests.len(), files.len())
    }

    pub(crate) fn prepare(&mut self, id: &str, level: &str, picked: &Selection, report: &mut Report) -> Result<Judged, String> {
        let mut chosen = self.chosen_tests(id, level, picked, report)?;
        let stored = self.judge_chosen(id, level, picked, &mut chosen, report)?;
        stored.retire_pending(self.world)?;
        Ok(stored)
    }

    fn run_files(&mut self, to_run: &[(TestCase, Vec<String>)], durations: &[Option<i64>], candidates: BTreeSet<String>,
        claims: &BTreeMap<String, Vec<Row>>, report: &mut Report) -> Result<Vec<(TestCase, String)>, String> {
        use std::sync::{Mutex, PoisonError};
        use std::time::Duration;

        let world = self.world;
        let mut launch = Launch {
            per_case: world.config.feedback.per_case.iter().cloned().collect(), candidates, left_out: self.scope.left_out.clone(),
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
        launch.exclusive = world.runners.prepare(to_run, self.ask.jobs.max(1))
            .map_err(|error| crate::prepare_error::prepare_error(error, report))?;
        for (case, _) in to_run {
            let kind = world.config.runner(&case.runner).map_or("", |r| r.kind.as_str());
            launch.files.insert(case.id.clone(), world.runners.runner(kind).file_of(case)?);
        }
        let (runners, config, ready) = (world.runners, world.config, world.ready);
        let ignored = self.ignored.clone();
        let bound = self.bound;
        let untraced = Mutex::new(None::<Duration>);
        let outcome = launch.run(world.store, world.platform, to_run, report, self.ask.jobs.max(1), ready,
            |case: &TestCase| crate::case_versions::case_versions(runners, config, case), |unit| {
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
                Err(mut error) => {
                    if let cjin_runner::RunError::Pending { tracer_fault: true, .. } = &error {
                        let met = bound.now();
                        let mut first = untraced.lock().unwrap_or_else(PoisonError::into_inner);
                        *first = Some(first.unwrap_or(met).min(met));
                    }
                    if let cjin_runner::RunError::Partial(kept) | cjin_runner::RunError::Bounded { kept, .. } = &mut error {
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
        self.proved.stopped += launch.stopped;
        self.proved.faults.extend(launch.faults);
        outcome.map(|()| launch.read_left_out)
    }
}
