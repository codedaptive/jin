use crate::cases::FileKind;
use crate::prove::{Decision, Run};
use crate::stored::outside_reads;
use crate::write::{write, Held};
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
        let listing_block = |source: &str| Step::Blocked(format!("{level} did not hold in {id} (the listing of {source} failed)"));
        let picked = match self.decided.get(&key) {
            Some(Decision::Holds(receipt)) => return Ok(match self.unlistable_nodes.get(id) {
                Some((source, _)) => listing_block(source),
                None if self.uncovered.contains(id) => uncovered(),
                None => Step::Holds(receipt.id()),
            }),
            Some(Decision::Picked(picked)) => picked.clone(),
            None => return Ok(Step::Blocked(format!("{level} was not decided in {id}"))),
        };
        let world = self.world;
        if let Some(source) = self.failed_for(id, level).filter(|_| !self.unlistable_nodes.contains_key(id)) {
            return Ok(listing_block(source));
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
        if self.proved.launched == 0 {
            crate::store_ready::store_ready(self.missing, self.ask)?;
        }
        let read = if stored.to_run.is_empty() {
            Vec::new()
        } else {
            self.owed.extend(stored.to_run.iter().map(|(case, _)| (
                case.clone(), files.get(&case.id).cloned().unwrap_or_else(|| case.file()),
            )));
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
        if !stored.left_out.is_empty() || !taken.is_empty() || self.left.get(&key).is_some_and(|paths| !paths.is_empty()) {
            return Ok(Step::Blocked(format!("{level} did not hold in {id} (tests were left out by this folder)")));
        }
        if self.uncovered.contains(id) {
            return Ok(uncovered());
        }
        if let Some((source, _)) = self.unlistable_nodes.get(id) {
            return Ok(listing_block(source));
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
        let (other_files, covered) = self.inventory_files(id)?;
        let held = Held { carried: picked.held, ignored: self.ignored.clone(), results, dropped, whole, rows, children,
            untold: self.listed.values().flatten().filter(|l| l.kind == FileKind::Untold).map(|l| l.case.id.clone()).collect(),
            other_files, covered, left_out: left_out + skipped };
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
}
