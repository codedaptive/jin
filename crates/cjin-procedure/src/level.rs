mod left_out;
mod prepare;
mod run_files;
mod step;

pub(crate) use self::step::Step;
use crate::prove::{Decision, Run};
use crate::stored::outside_reads;
use crate::write::{write, Held};
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_rows::{Row, WT};
use cjin_store::HeldTest;
use std::collections::{BTreeMap, BTreeSet};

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
            let status = if self.bounded.contains(source) { "was stopped; prove again" } else { "failed" };
            return Ok(Step::Blocked(format!("{level} did not hold in {id} (the listing of {source} {status})")));
        }
        let stored = match self.prepared.remove(&key) {
            Some(stored) => stored,
            None => self.prepare(id, level, &picked, report)?,
        };
        let changed = self.scope.changed.get(&key).cloned().unwrap_or_default();
        let files: BTreeMap<String, String> = self.files_of().into_iter().map(|(t, f)| (t.to_string(), f.to_string())).collect();
        let (ran, pending) = (report.ran.len(), report.pending.len());
        report.answered.extend(stored.answered.iter().chain(&stored.spared).cloned());
        let mut read = self.run_files(&stored, &picked.ids, report)?;
        let (gone, more_read, answers) = self.gone_at_run(id, level, &stored.to_run, ran, pending, &read, &files, &changed, report)?;
        read.extend(more_read);
        report.answered.extend(answers.iter().cloned());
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
        let mut results: Vec<HeldTest> = stored.answered.iter().chain(&answers)
            .map(|(c, a)| HeldTest { test: c.id.clone(), result: a.result_id.clone(), outcome: a.outcome.clone() }).collect();
        results.extend(report.ran[ran..].iter().map(|r| HeldTest { test: r.case.id.clone(), result: r.result_id.clone(), outcome: r.outcome.clone() }));
        let failed = results.iter().filter(|t| !matches!(t.outcome.as_str(), "pass" | "skipped")).count();
        let left = report.pending.len() - pending;
        let unlisted = self.unlisted_in(id);
        if failed > 0 || left > 0 || unlisted > 0 {
            let mut why = Vec::new();
            if unlisted > 0 { why.push(format!("{unlisted} could not be listed")); }
            if failed > 0 { why.push(format!("{failed} did not pass")); }
            if left > 0 { why.push(format!("{left} left to run; prove again")); }
            return Ok(Step::Blocked(format!("{level} did not hold in {id} ({})", why.join(", "))));
        }
        if self.uncovered.contains(id) {
            return Ok(uncovered());
        }
        if self.missing.unusable() {
            return Ok(Step::Holds(String::new()));
        }
        let mut dropped = stored.dropped;
        dropped.extend(gone);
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
            full: picked.all.is_some() && left_out + skipped == 0, left_out: left_out + skipped };
        match write(world, &self.scope, id, level, &changed, held, &files)? {
            Ok(rid) if rid.is_empty() => Ok(Step::Holds(rid)),
            Ok(rid) => {
                let receipt = world.store.receipt(&rid).map_err(|e| format!("4:{e}"))?;
                let count = receipt.as_ref().map_or(0, |r| r.tests.len());
                if left_out > 0 {
                    report.findings.push(format!(
                        "{id} {level}: {left_out} listed tests in {left_files} files were left out: their level cannot be told, \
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
            Err(why) => {
                report.add_fault(cjin_cases::ToolFault::from_text(&why).unwrap_or_else(cjin_cases::ToolFault::internal));
                report.findings.push(format!("{id} {level}: the store refused its receipt: {why}"));
                Ok(Step::Blocked(format!("{level} did not hold in {id} (its receipt was refused: {why})")))
            }
        }
    }
}
