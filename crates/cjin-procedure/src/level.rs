//! One node at one level: trusted by its receipt, or its picked tests answered or run and its receipt written.
use crate::prove::{Decision, Run};
use crate::spare::spare;
use crate::scope::within;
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

/// How one node at one level ended: it holds by the receipt with this id, or it did not hold and blocks the levels
/// above it, with why.
pub(crate) enum Step {
    Holds(String),
    Blocked(String),
}

impl Run<'_> {
    /// Node `id` at `level`. Decided to hold by its receipt: say nothing more. Otherwise answer the picked tests from
    /// their stored results, run the rest, and write the receipt when every test holds (ruling 34: a test the runner
    /// gives no result for is never a pass; a level with no test holds and says so). A runner root it needed whose
    /// listing failed blocks it, known test ids or none. `children` are the receipts
    /// below it relied on.
    pub(crate) fn level(&mut self, id: &str, level: &str, children: Vec<String>, report: &mut Report) -> Result<Step, String> {
        let key = (id.to_string(), level.to_string());
        let picked = match self.decided.get(&key) {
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
        report.findings.extend(stored.foreign.iter().cloned());
        report.answered.extend(stored.answered.iter().chain(&stored.spared).cloned());
        if !stored.held.is_empty() {
            let reasons = stored.held.iter().flat_map(|(_, why)| why.iter().cloned());
            report.refusal = Some(report.refusal.take().into_iter().chain(reasons).collect::<Vec<_>>().join("\n"));
            report.pending.extend(stored.held.iter().cloned());
        }
        self.run_files(&stored.to_run, &stored.estimates, stored.candidates.clone(), &stored.claims, report)?;
        if id != ROOT {
            for ran in &report.ran[ran..] {
                let read: BTreeSet<String> = ran.reads.iter()
                    .filter(|r| r.kind == WT && !crate::scope::within(&self.scope.node(id).paths, &r.name))
                    .map(|r| r.name.clone()).collect();
                report.findings.extend(outside_reads(&self.scope, level, &ran.case.id, &read));
            }
        }
        let failed = stored.answered.iter().map(|(c, a)| (&c.id, &a.outcome)).chain(report.ran[ran..].iter().map(|r| (&r.case.id, &r.outcome)))
            .filter(|(_, outcome)| *outcome != "pass").count();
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
        let mut results: Vec<HeldTest> = stored.answered.iter()
            .map(|(c, a)| HeldTest { test: c.id.clone(), result: a.result_id.clone(), outcome: a.outcome.clone() }).collect();
        results.extend(report.ran[ran..].iter().map(|r| HeldTest { test: r.case.id.clone(), result: r.result_id.clone(), outcome: r.outcome.clone() }));
        let mut rows: Vec<Row> = stored.rows.into_iter().flat_map(|(_, rows)| rows).collect();
        rows.extend(report.ran[ran..].iter().flat_map(|r| r.rows.iter().cloned()));
        let whole = picked.files.keys().cloned().collect();
        let (left_out, left_files) = self.left_out(id);
        let held = Held { results, whole, rows, children, full: picked.all.is_some() && left_out == 0, left_out };
        match write(world, &self.scope, id, level, &changed, held, &files)? {
            Ok(rid) => {
                let receipt = world.store.receipt(&rid).map_err(|e| format!("4:{e}"))?;
                let count = receipt.as_ref().map_or(0, |r| r.tests.len());
                if left_out > 0 {
                    report.findings.push(format!(
                        "{id} {level}: {left_out} listed tests in {left_files} files that declare no level were left out, so its \
                         receipt stands only for the tests it holds (partial). Declare their level (cjin init --undeclared prints \
                         each line) for a complete receipt."
                    ));
                }
                if count == 0 {
                    report.findings.push(format!("{id} {level} holds with no test: none ran here and none holds a result; receipt {} written.", &rid[..12]));
                } else {
                    report.findings.push(format!("{id} {level} holds; receipt {} written ({count} tests).", &rid[..12]));
                }
                Ok(Step::Holds(rid))
            }
            Err(why) => {
                self.refused = true;
                report.findings.push(format!("{id} {level}: the store refused its receipt: {why}"));
                Ok(Step::Blocked(format!("{level} did not hold in {id} (its receipt was refused: {why})")))
            }
        }
    }

    /// How many listed tests of node `id` were left out because their files declare no level, and in how many files:
    /// those in its paths, or, for the repository node, every one listed. A receipt with any is partial (ruling 74).
    fn left_out(&self, id: &str) -> (usize, usize) {
        let mut tests = BTreeSet::new();
        let mut files = BTreeSet::new();
        for listed in self.listed.values().flatten().filter(|l| matches!(l.kind, crate::cases::FileKind::Undeclared | crate::cases::FileKind::Untold)) {
            if id == ROOT || crate::scope::within(&self.scope.node(id).paths, &listed.file) {
                tests.insert(&listed.case.id);
                files.insert(&listed.file);
            }
        }
        (tests.len(), files.len())
    }

    /// The picked tests of node `id` at `level` judged against their stored results, before anything runs: the
    /// listed tests it names (`cases`), each answered, held or to run, with ruling 39 applied to the doubtful ones. A
    /// test picked for its stored failure, error or dispute is judged even when no listing names it now (ruling 43).
    pub(crate) fn prepare(&mut self, id: &str, level: &str, picked: &Selection, report: &mut Report) -> Result<Stored, String> {
        let key = (id.to_string(), level.to_string());
        let changed = self.scope.changed.get(&key).cloned().unwrap_or_default();
        let (mut cases, doubtful) = self.cases(id, level, picked, report)?;
        let have: BTreeSet<String> = cases.iter().chain(&doubtful).map(|(case, _)| case.id.clone()).collect();
        for (test, why) in &picked.ids {
            if have.contains(test) || !why.iter().any(|w| w.starts_with(crate::failing::STORED)) {
                continue;
            }
            if let Some(case) = self.world.config.runners.iter().find_map(|runner| TestCase::parse(test, runner)) {
                cases.push((case, why.clone()));
            }
        }
        self.missing(id, level, picked, &changed, &have)?;
        let doubtful_ids: BTreeSet<String> = doubtful.iter().map(|(case, _)| case.id.clone()).collect();
        cases.extend(doubtful);
        let files: BTreeMap<String, String> = self.files_of().into_iter().map(|(t, f)| (t.to_string(), f.to_string())).collect();
        let mut stored = stored(self.world, &self.scope, id, level, &changed, cases, &files, true)?;
        spare(self.world, &mut stored, &doubtful_ids, &changed.files)?;
        stored.spared.extend(self.spared.remove(&key).unwrap_or_default());
        Ok(stored)
    }

    /// Err `3:` naming each test `picked` names by its own id that no listing names now with nothing to explain it:
    /// its file is still there and neither changed nor picked whole, so the test was renamed by something outside its
    /// file (a generated parameter, for one) and Jin cannot tell which listed test stands for it. For a test Ting could
    /// not place in a file, its file is its test target's folder (ruling 81): it is there while a file is in it, and
    /// changed when a file in it changed or was picked. A test picked for its stored failure is judged by its stored
    /// result instead (`prepare`).
    fn missing(&self, id: &str, level: &str, picked: &Selection, changed: &crate::scope::Changed, have: &BTreeSet<String>) -> Result<(), String> {
        if picked.all.is_some() {
            return Ok(());
        }
        let listed: BTreeSet<&str> = self.listed.values().flatten().map(|l| l.case.id.as_str()).collect();
        let mut lines = Vec::new();
        for (test, why) in &picked.ids {
            if have.contains(test) || listed.contains(test.as_str()) || why.iter().any(|w| w.starts_with(crate::failing::STORED)) {
                continue;
            }
            let Some(file) = crate::write::file_of(self.world, test)? else { continue };
            if let Some(folder) = file.strip_suffix('/') {
                let folder = [folder.to_string()];
                let present = self.scope.states.0.iter().any(|(f, s)| s != cjin_rows::ABSENT && within(&folder, f));
                let moved = changed.files.iter().chain(picked.files.keys()).any(|f| within(&folder, f));
                if !present || moved {
                    continue;
                }
            } else if self.scope.states.file(&file) == cjin_rows::ABSENT || changed.files.contains(&file) || picked.files.contains_key(&file) {
                continue;
            }
            lines.push(format!(
                "{test} was picked ({}), but no listing names it now, though its file {file} is still there and did not change: \
                 its id is made when the tests are collected (a generated parameter, for one), so Jin cannot tell which listed \
                 test stands for it now.", why.join(", ")
            ));
        }
        if lines.is_empty() {
            return Ok(());
        }
        let zone = id.strip_prefix("zone:").map(|z| format!(" --zone {z}")).unwrap_or_default();
        lines.push(format!("Run every test of {id} at {level} once: cjin prove --level {level}{zone} --full --because \"<why>\"."));
        Err(format!("3:{}", lines.join("\n")))
    }

    /// Runs `to_run`, a file's tests together and `jobs` file runs at once, each launch asking `ready` whether the
    /// time it needs is left; what is not launched is left pending, for the same command to run next. Nothing is
    /// prepared or built when not even the first file run has time (`fits`). Each run's rows gain its `claims`, so its result
    /// says the code it was recorded at.
    fn run_files(&mut self, to_run: &[(TestCase, Vec<String>)], durations: &[Option<i64>], candidates: BTreeSet<String>,
        claims: &BTreeMap<String, Vec<Row>>, report: &mut Report) -> Result<(), String> {
        let world = self.world;
        let mut launch = Launch { per_case: world.config.feedback.per_case.iter().cloned().collect(), candidates, ..Launch::default() };
        launch.durations = to_run.iter().zip(durations).filter_map(|((case, _), ms)| Some((case.id.clone(), (*ms)?))).collect();
        if to_run.is_empty() {
            return Ok(());
        }
        if !(world.fits)(launch.first_need(to_run)) {
            report.pending.extend_from_slice(to_run);
            report.remaining = report.pending.len();
            return Ok(());
        }
        launch.exclusive = world.runners.prepare(to_run, self.ask.jobs.max(1))?;
        for (case, _) in to_run {
            let kind = world.config.runner(&case.runner).map_or("", |r| r.kind.as_str());
            launch.files.insert(case.id.clone(), world.runners.runner(kind).file_of(case)?);
        }
        let (runners, config, ready) = (world.runners, world.config, world.ready);
        let outcome = launch.run(world.store, world.platform, to_run, report, self.ask.jobs.max(1), ready, |unit| {
            let case = unit[0];
            let runner = config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
            let claim = |run: &mut cjin_runner::TestRun, case: &TestCase| {
                run.rows.extend(claims.get(&case.id).into_iter().flatten().cloned());
                run.rows.sort();
                run.rows.dedup();
            };
            match runners.runner(&runner.kind).run_file(unit) {
                Ok(mut runs) => {
                    runs.iter_mut().zip(unit).for_each(|(run, case)| claim(run, case));
                    Ok(runs)
                }
                Err(cjin_runner::RunError::Partial(mut kept)) => {
                    kept.iter_mut().zip(unit).for_each(|(run, case)| if let Some(run) = run { claim(run, case) });
                    Err(cjin_runner::RunError::Partial(kept))
                }
                Err(error) => Err(error),
            }
        });
        self.proved.launched += launch.launched;
        self.proved.stopped += launch.stopped;
        self.proved.faults.extend(launch.faults);
        self.proved.tracer_fault |= launch.tracer_fault;
        outcome
    }
}
