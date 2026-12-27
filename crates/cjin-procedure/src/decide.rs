use crate::failing::failing;
use crate::holds::broken;
use crate::prove::{Decision, Run};
use crate::select::{select, Selection};
use cjin_report::Report;

impl Run<'_> {
    fn pick_unheld(picked: &mut Selection, unheld: Vec<String>, receipt: &str) {
        for file in unheld {
            Selection::add(&mut picked.files, &file, format!("new or changed test file under partial receipt {receipt}"));
        }
    }

    pub(crate) fn decide(&self, id: &str, level: &str, report: &mut Report) -> Result<Decision, cjin_runner::RunFault> {
        let world = self.world;
        let (code, now) = self.scope.code(id);
        let changed = self.scope.changed.get(&(id.to_string(), level.to_string())).cloned().unwrap_or_default();
        let unrun = if self.ask.include_ignored { self.unrun_ignored(id, level)? } else { Vec::new() };
        let (failing, unread) = failing(world, &self.scope, id, level, &changed, &self.unsettled)?;
        crate::name_unread::name_unread(&unread, self.missing, report);
        let stored_receipt = if cjin_rows::never_equal(&code) { None } else {
            world.store.receipt_for(id, level, &code).map_err(|e| format!("4:{e}"))?
        };
        let mut unheld = Vec::new();
        if let Some(receipt) = &stored_receipt {
            if !receipt.complete {
                unheld = crate::unheld_files::unheld_files(&self.scope, id, level);
            }
            let left = crate::left_by::left_by(receipt, &now);
            match broken(world, receipt)? {
                None if !unrun.is_empty() => {
                    report.findings.push(format!(
                        "{id} {level}: receipt {} does not answer for {} ignored tests without a stored pass; they are picked.",
                        &receipt.id()[..12], unrun.len()
                    ));
                }
                None if !failing.is_empty() && !self.missing.unusable() => {
                    let (test, outcome) = &failing[0];
                    let more = cjin_cases::and_more(&failing, 1).map_or_else(String::new, |m| format!(" {m}"));
                    report.findings.push(format!("{id} {level}: receipt {} is not trusted: {test}{more} has a stored {outcome} for the code now.", &receipt.id()[..12]));
                }
                None if !left.is_empty() => {
                    report.findings.push(format!(
                        "{id} {level}: receipt {} left out tests whose inputs its folder did not hold ({}); they are picked again.",
                        &receipt.id()[..12], left.join(", ")
                    ));
                }
                None if (self.ask.full || self.scope.no_ting) && !receipt.complete => {
                    let run = if self.ask.full { "a full run" } else { "a full set" };
                    report.findings.push(format!("{id} {level}: receipt {} stands only for the tests it holds; {run} does not trust it.", &receipt.id()[..12]));
                }
                None if !unheld.is_empty() => {
                    report.findings.push(format!(
                        "{id} {level}: receipt {} stands only for the tests it holds; new or changed files are picked ({}). Tests it holds answer from stored results.",
                        &receipt.id()[..12], unheld.join(", ")
                    ));
                }
                None => {
                    return Ok(Decision::Holds {
                        receipt: receipt.id(), tests: receipt.tests.len(), complete: receipt.complete,
                    });
                }
                Some(why) => report.findings.push(format!("{id} {level}: receipt {} no longer holds: {why}.", &receipt.id()[..12])),
            }
        }
        let full = self.ask.full.then_some(self.ask.because.as_str());
        let settings = crate::settings_moved::settings_moved(world, id, level, stored_receipt.as_ref())?;
        let mut picked = select(world, &self.scope, id, level, &changed, full, &self.ignored, self.ask.include_ignored, &mut report.findings)?;
        if let Some(receipt) = &stored_receipt {
            Self::pick_unheld(&mut picked, unheld, &receipt.id()[..12]);
        }
        if settings && picked.all.is_none() {
            picked.all = Some(crate::settings_moved::SETTINGS_MOVED.to_string());
        }
        for test in unrun {
            Selection::add(&mut picked.ids, &test, "ignored, with no stored pass (--include-ignored)".into());
        }
        for (test, failure) in failing {
            Selection::add(&mut picked.ids, &test, format!("{}{failure} for the code now", crate::failing::STORED));
            picked.failure_holds.insert(test.clone(), failure.holds);
            report.last_results.insert(test, failure.outcome);
        }
        crate::absent_picks::absent_picks(world, &self.scope, &mut picked)?;
        Ok(Decision::Picked(picked))
    }
}
