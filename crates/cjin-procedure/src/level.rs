//! One node at one level: trust its receipt, or pick, answer and run its tests and write its receipt.
use crate::prove::Run;
use crate::select::{select, Selection};
use crate::stored::stored;
use crate::write::write;
use cjin_batch::Batch;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_rows::{Row, OUT};
use cjin_store::HeldTest;
use cjin_ting::Passage;
use std::collections::{BTreeMap, BTreeSet};

/// How one node at one level ended: it holds (with the receipt it holds by, none under `--plan`), or it did not hold
/// and blocks the levels above it, with why.
pub(crate) enum Step {
    Holds(Option<String>),
    Blocked(String),
}

impl Run<'_> {
    /// Node `id` at `level`. Its receipt there matches the code and its outside files: say so and look no deeper.
    /// Otherwise pick the tests the change needs, answer what stored results still hold, run the rest, and write the
    /// receipt when every test holds. `children` are the receipts below it relies on.
    pub(crate) fn level(&mut self, id: &str, level: &str, children: Vec<String>, report: &mut Report) -> Result<Step, String> {
        let world = self.world;
        let (code, _) = self.scope.code(id);
        if let Some(receipt) = world.store.receipt_for(id, level, &code).map_err(|e| format!("4:{e}"))? {
            let outside_holds = receipt.outside.iter().all(|(path, hash)| world.rows.current(&Row::new(OUT, path.as_str(), hash.as_str())) == *hash);
            if outside_holds {
                let rid = receipt.id();
                report.receipts.push(format!("{id} {level}: receipt {} holds.", &rid[..12]));
                return Ok(Step::Holds(Some(rid)));
            }
        }
        let changed = self.scope.changed.get(&(id.to_string(), level.to_string())).cloned().unwrap_or_default();
        let full = self.ask.full.then_some(self.ask.because.as_str());
        let picked = select(world, &self.scope, id, level, &changed, full)?;
        if id == ROOT {
            self.passages(&picked, report)?;
        }
        let wanted = self.wanted(id, level, &picked)?;
        if self.ask.plan {
            for (file, why) in &wanted {
                report.planned.push(format!("{id} {level}: the tests in {file} ({})", why.join(", ")));
            }
            if wanted.is_empty() {
                report.planned.push(format!("{id} {level}: no test; the change reaches none at this level."));
            }
            return Ok(Step::Holds(None));
        }
        let (ran, pending, refusal) = (report.ran.len(), report.pending.len(), report.refusal.clone());
        let cases = self.cases(id, level, &wanted, report)?;
        let stored = stored(world.store, world.rows, cases)?;
        report.answered.extend(stored.answered.iter().cloned());
        if !stored.held.is_empty() {
            let reasons = stored.held.iter().flat_map(|(_, why)| why.iter().cloned());
            report.refusal = Some(report.refusal.take().into_iter().chain(reasons).collect::<Vec<_>>().join("\n"));
            report.pending.extend(stored.held.iter().cloned());
        }
        self.run_batch(&stored.to_run, &stored.estimates, stored.candidates.clone(), report)?;
        let failed = stored.answered.iter().map(|(c, a)| (&c.id, &a.outcome)).chain(report.ran[ran..].iter().map(|r| (&r.case.id, &r.outcome)))
            .filter(|(_, outcome)| *outcome != "pass").count();
        let left = report.pending.len() - pending;
        if failed > 0 || left > 0 || report.refusal != refusal {
            let mut why = Vec::new();
            if failed > 0 { why.push(format!("{failed} did not pass")); }
            if left > 0 { why.push(format!("{left} left to run; prove again")); }
            if report.refusal != refusal { why.push("a test was refused".to_string()); }
            return Ok(Step::Blocked(format!("{level} did not hold in {id} ({})", why.join(", "))));
        }
        let mut results: Vec<HeldTest> = stored.answered.iter()
            .map(|(c, a)| HeldTest { test: c.id.clone(), result: a.result_id.clone(), outcome: a.outcome.clone() }).collect();
        results.extend(report.ran[ran..].iter().map(|r| HeldTest { test: r.case.id.clone(), result: r.result_id.clone(), outcome: r.outcome.clone() }));
        let mut rows: Vec<Row> = stored.rows.into_iter().flat_map(|(_, rows)| rows).collect();
        rows.extend(report.ran[ran..].iter().flat_map(|r| r.rows.iter().cloned()));
        let rid = write(world, &self.scope, id, level, &changed, results, &rows, children)?;
        report.findings.push(format!("{id} {level} holds; receipt {} written.", &rid[..12]));
        Ok(Step::Holds(Some(rid)))
    }

    /// The test files of node `id` at `level` to run, each with why: the picked files, and the files of the picked ids
    /// that are tests of this node at this level.
    fn wanted(&self, id: &str, level: &str, picked: &Selection) -> Result<BTreeMap<String, Vec<String>>, String> {
        let world = self.world;
        let mut wanted: BTreeMap<String, Vec<String>> = picked.files.clone();
        for (test, why) in &picked.ids {
            let Some(runner) = world.config.runners.iter().find(|r| test.starts_with(&format!("{}:", r.name))) else { continue };
            let Some(case) = TestCase::parse(test, runner) else { continue };
            let file = world.runners.runner(&runner.kind).file_of(&case)?;
            if self.scope.owns(id, level, &file) {
                let reasons = wanted.entry(file).or_default();
                reasons.extend(why.iter().filter(|w| !reasons.contains(w)).cloned().collect::<Vec<_>>());
            }
        }
        Ok(wanted)
    }

    /// The test cases of the `wanted` files, each with why its file was picked, listed from the roots that hold them.
    /// A case written inside a product file is never run; its file is reported once.
    fn cases(&mut self, id: &str, level: &str, wanted: &BTreeMap<String, Vec<String>>, report: &mut Report)
        -> Result<Vec<(TestCase, Vec<String>)>, String> {
        let world = self.world;
        let configs: Vec<RunnerConfig> = world.config.runners.iter().map(|runner| {
            let mut roots = runner.roots.clone();
            roots.retain(|root| wanted.keys().any(|file| file == &root.path || file.starts_with(&format!("{}/", root.path))));
            RunnerConfig { roots, ..runner.clone() }
        }).filter(|runner| !runner.roots.is_empty()).collect();
        if configs.is_empty() {
            return Ok(Vec::new());
        }
        let runners = world.runners;
        let current = |row: &Row| world.rows.current(row);
        let (tests, _, ignored, refused) = cjin_discovery::discover_all(
            &configs, &|kind| runners.runner(kind), &|roots| runners.prebuild(roots), &current, world.store,
        )?;
        if !refused.messages.is_empty() {
            self.proved.tracer_fault |= refused.tracer_fault;
            let joined = report.refusal.take().into_iter().chain(refused.messages).collect::<Vec<_>>().join("\n");
            report.refusal = Some(joined);
        }
        self.gone |= !refused.findings.is_empty();
        report.findings.extend(refused.findings);
        report.pending.extend(refused.pending);
        report.findings.extend(ignored);
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        for case in tests.into_iter().filter(|case| seen.insert(case.id.clone())) {
            let runner = world.config.runner(&case.runner).map_or("", |r| r.kind.as_str());
            let file = world.runners.runner(runner).file_of(&case)?;
            if !self.scope.listing.contains_key(&file) {
                if self.product.insert(file.clone()) {
                    report.not_run.push(format!(
                        "{file}: a test written inside a product file is never run. Move it to a test file that declares its level (codechi:test <level>)."
                    ));
                }
                continue;
            }
            if let Some(why) = wanted.get(&file).filter(|_| self.scope.owns(id, level, &file)) {
                out.push((case, why.clone()));
            }
        }
        Ok(out)
    }

    /// Runs `to_run` through the batch, as many as fit this invocation's limits; the rest are left for the next.
    fn run_batch(&mut self, to_run: &[(TestCase, Vec<String>)], estimates: &[i64], candidates: BTreeSet<String>,
        report: &mut Report) -> Result<(), String> {
        let world = self.world;
        let all: Vec<i64> = self.spent.iter().chain(estimates).copied().collect();
        let fit = cjin_limits::fitting(&all).saturating_sub(self.spent.len()).min(to_run.len());
        let cases = &to_run[..fit];
        let mut batch = Batch { per_case: world.config.feedback.per_case.iter().cloned().collect(), candidates, ..Batch::default() };
        if !cases.is_empty() {
            batch.exclusive = world.runners.prepare(cases)?;
            for (case, _) in cases {
                let kind = world.config.runner(&case.runner).map_or("", |r| r.kind.as_str());
                batch.files.insert(case.id.clone(), world.runners.runner(kind).file_of(case)?);
            }
            let (runners, config, ready) = (world.runners, world.config, world.ready);
            batch.run(world.store, world.platform, cases, report, 1, || ready(), |unit| {
                let case = unit[0];
                let runner = config.runner(&case.runner).ok_or_else(|| format!("no runner {}", case.runner))?;
                runners.runner(&runner.kind).run_file(unit)
            })?;
        }
        report.pending.extend_from_slice(&to_run[fit..]);
        report.remaining = report.pending.len();
        self.spent.extend_from_slice(&estimates[..fit]);
        self.proved.faults.extend(batch.faults);
        self.proved.tracer_fault |= batch.tracer_fault;
        Ok(())
    }

    /// For each picked test above the zones and each visited zone, what Ting says of the way it reaches the zone
    /// (ruling 8): through the interface trusts the zone's receipt; around it, and until Ting can tell, the test covers
    /// the zone's whole code, said each time.
    fn passages(&self, picked: &Selection, report: &mut Report) -> Result<(), String> {
        let mut said = BTreeSet::new();
        for test in picked.files.keys() {
            for zone in &self.scope.zones {
                let node = self.scope.node(zone);
                let line = match self.world.ting.passage(test, &node.paths).map_err(|e| format!("3:{e}"))? {
                    Passage::Through => continue,
                    Passage::Around => format!("{test} reaches {zone} around its interface; the zone's receipt is not trusted for it."),
                    Passage::CannotSay => format!("Ting cannot yet say whether {test} reaches {zone} through its interface."),
                };
                if said.insert(line.clone()) {
                    report.findings.push(line);
                }
            }
        }
        Ok(())
    }
}
