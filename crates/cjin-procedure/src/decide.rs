use crate::failing::failing;
use crate::holds::broken;
use crate::prove::{Decision, Run};
use crate::select::{select, Selection};
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn decide(&self, id: &str, level: &str, report: &mut Report) -> Result<Decision, String> {
        let world = self.world;
        let (code, now) = self.scope.code(id);
        let changed = self.scope.changed.get(&(id.to_string(), level.to_string())).cloned().unwrap_or_default();
        let unrun = if self.ask.include_ignored { self.unrun_ignored(id, level)? } else { Vec::new() };
        let failing = failing(world, &self.scope, id, level, &changed, &self.unsettled)?;
        let unstored = if let Some(receipt) = world.store.receipt_for(id, level, &code).map_err(|e| format!("4:{e}"))? {
            let left = crate::left_by::left_by(&receipt, &now);
            match broken(world, self.missing, &receipt)? {
                None if !unrun.is_empty() => {
                    report.findings.push(format!(
                        "{id} {level}: receipt {} does not answer for {} ignored tests without a stored pass; they are picked.",
                        &receipt.id()[..12], unrun.len()
                    ));
                }
                None if !failing.is_empty() => {
                    let (test, outcome) = &failing[0];
                    let more = if failing.len() > 1 { format!(" and {} more", failing.len() - 1) } else { String::new() };
                    report.findings.push(format!("{id} {level}: receipt {} is not trusted: {test}{more} has a stored {outcome} for the code now.", &receipt.id()[..12]));
                }
                None if !left.is_empty() => {
                    report.findings.push(format!(
                        "{id} {level}: receipt {} left out tests whose inputs its folder did not hold ({}); they are picked again.",
                        &receipt.id()[..12], left.join(", ")
                    ));
                }
                None if self.ask.full => {
                    report.findings.push(format!("{id} {level}: receipt {} does not answer a full run; every test it holds runs again.", &receipt.id()[..12]));
                }
                None => {
                    let rid = receipt.id();
                    let stands = if receipt.complete { "every test" } else { "the tests it holds" };
                    report.receipts.push(format!("{id} {level}: receipt {} holds ({stands}, {} tests).", &rid[..12], receipt.tests.len()));
                    report.held += receipt.tests.len();
                    return Ok(Decision::Holds(rid));
                }
                Some(why) => report.findings.push(format!("{id} {level}: receipt {} no longer holds: {why}.", &receipt.id()[..12])),
            }
            crate::holds::unstored(self.missing, &receipt).unwrap_or_default()
        } else { Vec::new() };
        let full = self.ask.full.then_some(self.ask.because.as_str());
        let mut picked = select(world, &self.scope, id, level, &changed, full, &self.ignored, self.ask.include_ignored, &mut report.findings)?;
        for test in unstored {
            Selection::add(&mut picked.ids, &test, "the result its receipt held is no longer stored".into());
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
