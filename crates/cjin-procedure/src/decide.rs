use crate::failing::failing;
use crate::holds::broken;
use crate::prove::{Decision, Run};
use crate::select::select;
use crate::selection::Selection;
use cjin_report::Report;

impl Run<'_> {
    fn pick_unheld(picked: &mut Selection, unheld: Selection) {
        for (target, picks) in [
            (&mut picked.files, unheld.files),
            (&mut picked.ids, unheld.ids),
            (&mut picked.uncertain, unheld.uncertain),
        ] {
            for (key, reasons) in picks {
                for reason in reasons {
                    Selection::add(target, &key, reason);
                }
            }
        }
        picked.uncertain.retain(|file, _| !picked.files.contains_key(file));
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
        let mut unheld = Selection::default();
        let mut unstored = Vec::new();
        if let Some(receipt) = &stored_receipt {
            world.rows.outside_fault().map_or(Ok(()), Err)?;
            if !receipt.complete {
                unheld = crate::unheld_files::unheld_files(self, id, level, &changed, receipt)?;
            }
            let names = unheld.files.keys().chain(unheld.uncertain.keys()).chain(unheld.ids.keys()).map(String::as_str).collect::<Vec<_>>();
            let left = crate::left_by::left_by(receipt, &now);
            match broken(world, self.missing, receipt)? {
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
                None if !names.is_empty() => {
                    report.findings.push(format!(
                        "{id} {level}: receipt {} stands only for the tests it holds; new or changed files are picked ({}). Tests it holds answer from stored results.",
                        &receipt.id()[..12], names.join(", ")
                    ));
                }
                None => {
                    return Ok(Decision::Holds {
                        receipt: receipt.id(), tests: receipt.tests.len(), complete: receipt.complete,
                    });
                }
                Some(_) if self.missing.unusable() => {}
                Some(why) => {
                    report.findings.push(format!("{id} {level}: receipt {} no longer holds: {why}.", &receipt.id()[..12]));
                    unstored = crate::unstored_results::unstored_results(self.missing, receipt).unwrap_or_default();
                }
            }
        }
        let full = self.ask.full.then_some(self.ask.because.as_str());
        let settings = crate::settings_moved::settings_moved(world, id, level, stored_receipt.as_ref())?;
        let mut picked = select(world, &self.scope, id, level, &changed, full, &self.ignored, self.ask.include_ignored, &mut report.findings)?;
        Self::pick_unheld(&mut picked, unheld);
        if settings && picked.all.is_none() {
            picked.all = Some(crate::settings_moved::SETTINGS_MOVED.to_string());
        }
        for test in unrun {
            Selection::add(&mut picked.ids, &test, "ignored, with no stored pass (--include-ignored)".into());
        }
        for (test, _) in unstored.into_iter().filter(|(_, gone)| *gone) {
            Selection::add(&mut picked.ids, &test, "the result its receipt holds is no longer stored".into());
        }
        self.hold_results(&failing.iter().filter_map(|(_, f)| f.result_id.clone()).collect::<Vec<_>>(), &[])?;
        for (test, failure) in failing {
            Selection::add(&mut picked.ids, &test, format!("{}{failure} for the code now", crate::failing::STORED));
            picked.failure_holds.insert(test.clone(), failure.result_id.is_some());
            report.last_results.insert(test, failure.outcome);
        }
        crate::absent_picks::absent_picks(world, &self.scope, &mut picked)?;
        Ok(Decision::Picked(picked))
    }
}
