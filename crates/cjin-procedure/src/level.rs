use crate::cases::FileKind;
use crate::prove::{Decision, Run};
use cjin_rows::skip;
use crate::spare::spare;
use crate::select::Selection;
use crate::stored::{outside_reads, stored, Stored};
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

fn refused_receipt(report: &mut Report, id: &str, level: &str, why: &str) -> Step {
    match why {
        _ if why.contains(" is disputed: ") => report.disputed_receipt = true,
        _ if why.ends_with(" no longer holds.") => report.unkept_receipt = true,
        _ => report.add_fault(cjin_cases::ToolFault::from_text(why).unwrap_or_else(cjin_cases::ToolFault::internal)),
    }
    report.findings.push(format!("{id} {level}: the store refused its receipt: {why}"));
    Step::Blocked(format!("{level} did not hold in {id} (its receipt was refused: {why})"))
}

impl Run<'_> {
    pub(crate) fn level(&mut self, id: &str, level: &str, children: Vec<String>, report: &mut Report) -> Result<Step, String> {
        let key = (id.to_string(), level.to_string());
        let uncovered = || Step::Blocked(format!("{level} did not hold in {id} (a changed file in it no runner covers)"));
        let picked = match self.decided.get(&key) {
            Some(Decision::Holds(_)) if self.uncovered.contains(id) => return Ok(uncovered()),
            Some(Decision::Holds(receipt)) => return Ok(Step::Holds(receipt.clone())),
            Some(Decision::Picked(picked)) => picked.clone(),
            None => return Ok(Step::Blocked(format!("{level} was not decided in {id}"))),
        };
        let world = self.world;
        if let Some(source) = self.failed_for(id, level) {
            return Ok(Step::Blocked(format!("{level} did not hold in {id} (the listing of {source} failed)")));
        }
        let stored = match self.prepared.remove(&key) {
            Some(stored) => stored,
            None => self.prepare(id, level, &picked, report)?,
        };
        let changed = self.scope.changed.get(&key).cloned().unwrap_or_default();
        let files: BTreeMap<String, String> = self.files_of().into_iter().map(|(t, f)| (t.to_string(), f.to_string())).collect();
        let (ran, pending, refusal) = (report.ran.len(), report.pending.len(), report.refusal.clone());
        for line in stored.foreign.into_iter().chain(stored.said) {
            if !report.findings.contains(&line) { report.findings.push(line); }
        }
        report.left_out.extend(stored.left_out.iter().map(|(case, path)| (case.id.clone(), path.clone())));
        report.answered.extend(stored.answered.iter().chain(&stored.spared).cloned());
        let read = if stored.to_run.is_empty() {
            Vec::new()
        } else {
            self.run_files(&stored.to_run, &stored.estimates, stored.candidates, &stored.claims, stored.holding, report)?
        };
        if self.scope.full {
            report.findings.extend(report.ran[ran..].iter().filter_map(|r| {
                if self.told.contains(&r.case.id) { return None; }
                let was = stored.prior.get(&r.case.id)?;
                let line = crate::outcome_change::outcome_change(&r.case.id, was, &r.outcome, &self.ask.because)?;
                self.told.insert(r.case.id.clone());
                Some(line)
            }));
        }
        let taken = crate::ran_left_out::ran_left_out(report, &read, &files);
        if id != ROOT {
            let wide = self.undeclared_cases();
            for ran in &report.ran[ran..] {
                if wide.contains(&ran.case.id) {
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
        if self.uncovered.contains(id) {
            return Ok(uncovered());
        }
        if self.missing.unusable() {
            return Ok(Step::Holds(String::new()));
        }
        let mut dropped = stored.dropped;
        let skipped = results.iter().filter(|t| t.outcome == "skipped").count();
        dropped.extend(results.iter().filter(|t| t.outcome == "skipped").map(|t| t.test.clone()));
        results.retain(|t| t.outcome == "pass" && !self.ignored.contains(&t.test));
        let mut rows: Vec<Row> = stored.rows.into_iter().flat_map(|(_, rows)| rows).collect();
        rows.extend(report.ran[ran..].iter().flat_map(|r| r.rows.iter().cloned()));
        let whole = picked.files.keys().cloned().collect();
        let (left_out, left_files) = self.left_out(id);
        let mut left = self.left.remove(&key).unwrap_or_default();
        left.extend(stored.left_out.iter().map(|(case, _)| files.get(&case.id).cloned().unwrap_or_else(|| case.file())));
        left.extend(taken);
        let held = Held { ignored: self.ignored.clone(), left, results, dropped, whole, rows, children,
            untold: self.listed.values().flatten().filter(|l| l.kind == FileKind::Untold).map(|l| l.case.id.clone()).collect(),
            full: picked.all.is_some() && left_out + skipped == 0, left_out: left_out + skipped };
        match write(world, &self.scope, id, level, &changed, held, &files)? {
            Ok(rid) if rid.is_empty() => Ok(Step::Holds(rid)),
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
        for listed in self.listed.values().flatten() {
            let Some(file) = (if listed.kind == FileKind::Untold { Some(listed.file.as_str()) } else { listed.undeclared_file(&self.scope) }) else { continue };
            if !cjin_nodes::undeclared_levels(&self.scope.tree, self.scope.zone_of(file).as_deref()).is_empty() {
                continue;
            }
            if id == ROOT || crate::scope::within(&self.scope.node(id).paths, file) {
                tests.insert(&listed.case.id);
                files.insert(file);
            }
        }
        (tests.len(), files.len())
    }

    pub(crate) fn prepare(&mut self, id: &str, level: &str, picked: &Selection, report: &mut Report) -> Result<Stored, String> {
        let key = (id.to_string(), level.to_string());
        let changed = self.scope.changed.get(&key).cloned().unwrap_or_default();
        let (mut cases, doubtful) = self.cases(id, level, picked, report)?;
        let have: BTreeSet<String> = cases.iter().chain(&doubtful).map(|(case, _)| case.id.clone()).collect();
        let mut elsewhere = BTreeSet::new();
        for (test, why) in &picked.ids {
            if have.contains(test) || !why.iter().any(|w| w.starts_with(crate::failing::STORED)) {
                continue;
            }
            if crate::listed_elsewhere::listed_elsewhere(&self.listed, &self.scope, id, level, test) {
                elsewhere.insert(test.clone());
                continue;
            }
            if let Some(case) = self.world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner)) {
                cases.push((case, why.clone()));
            }
        }
        let mut dropped = self.dropped(id, level, picked, &changed, &have)?;
        dropped.ids.extend(elsewhere);
        report.findings.extend(dropped.lines);
        cases.extend(dropped.cases);
        let doubtful_ids: BTreeSet<String> = doubtful.iter().map(|(case, _)| case.id.clone()).collect();
        cases.extend(doubtful);
        let files: BTreeMap<String, String> = self.files_of().into_iter().map(|(t, f)| (t.to_string(), f.to_string())).collect();
        let undeclared = self.undeclared_cases();
        let (wide, local): (Vec<_>, Vec<_>) = cases.into_iter().partition(|(case, _)| id != ROOT && undeclared.contains(&case.id));
        let mut stored = stored(self.world, &self.scope, id, level, &changed, local, &files, true)?;
        if !wide.is_empty() {
            let wide = crate::stored::stored(self.world, &self.scope, ROOT, level, &changed, wide, &files, true)?;
            stored.prior.extend(wide.prior);
            stored.holding.extend(wide.holding);
            stored.answered.extend(wide.answered);
            stored.to_run.extend(wide.to_run);
            stored.estimates.extend(wide.estimates);
            stored.rows.extend(wide.rows);
            stored.candidates.extend(wide.candidates);
            stored.claims.extend(wide.claims);
            stored.left_out.extend(wide.left_out);
        }
        stored.dropped = dropped.ids;
        if !self.scope.full {
            spare(self.world, &mut stored, &doubtful_ids, &changed.files)?;
            stored.spared.extend(self.spared.remove(&key).unwrap_or_default());
        }
        if self.scope.wide.is_some() {
            let first = crate::changed_tests::changed_tests(&self.scope, &stored.to_run, &self.files_of());
            crate::changed_tests_first::changed_tests_first(&mut stored.to_run, &mut stored.estimates, &first);
        }
        Ok(stored)
    }

    fn run_files(&mut self, to_run: &[(TestCase, Vec<String>)], durations: &[Option<i64>], candidates: BTreeSet<String>,
        claims: &BTreeMap<String, Vec<Row>>, mut holding: BTreeMap<String, Vec<String>>, report: &mut Report,
    ) -> Result<Vec<(TestCase, String)>, String> {
        let world = self.world;
        let mut launch = Launch {
            holding: to_run.iter().filter_map(|(case, _)| holding.remove_entry(&case.id)).collect(),
            per_case: world.config.feedback.per_case.iter().cloned().collect(), candidates, left_out: self.scope.left_out.clone(),
            left_out_folders: self.scope.left_out_folders.clone(), replacing: self.scope.full,
            saved: crate::saved_ids::saved_ids(report),
            first: if self.scope.wide.is_some() { crate::changed_tests::changed_tests(&self.scope, to_run, &self.files_of()) } else { BTreeSet::new() },
            ..Launch::default()
        };
        launch.durations = to_run.iter().zip(durations).filter_map(|((case, _), ms)| Some((case.id.clone(), (*ms)?))).collect();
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
