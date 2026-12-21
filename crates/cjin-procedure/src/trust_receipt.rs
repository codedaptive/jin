use crate::failure::Failure;
use crate::holds::broken;
use crate::prove::{Decision, Run};
use crate::scope::Changed;
use cjin_report::Report;
use cjin_store::Receipt;

impl Run<'_> {
    pub(crate) fn trust_receipt(&self, receipt: &Receipt, changed: &Changed, unrun: usize,
        failing: &[(String, Failure)], left: &[String], report: &mut Report) -> Result<Option<Decision>, String> {
        let (id, level) = (&receipt.node, &receipt.level);
        let rid = receipt.id();
        let name = format!("{id} {level}: receipt {}", &rid[..12]);
        if let Some(why) = broken(self.world, self.missing, receipt)? {
            report.findings.push(format!("{name} no longer holds: {why}."));
            return Ok(None);
        }
        if unrun > 0 {
            report.findings.push(format!("{name} does not answer for {unrun} ignored tests without a stored pass; they are picked."));
        }
        if let Some((test, outcome)) = failing.first() {
            let more = more_failures(failing.len());
            report.findings.push(format!("{name} is not trusted: {test}{more} has a stored {outcome} for the code now."));
            return Ok(None);
        }
        if !left.is_empty() {
            report.findings.push(format!("{name} left out tests whose inputs its folder did not hold ({}); they are picked again.", left.join(", ")));
        }
        if self.ask.full {
            report.findings.push(format!("{name} does not answer a full run; every test it holds runs again."));
            return Ok(None);
        }
        let forced = unrun > 0 || !left.is_empty();
        if !receipt.complete {
            if let Some(picked) = self.partial_picks(id, level, changed, receipt, forced, report)? {
                return Ok(Some(Decision::Picked(picked)));
            }
        } else if forced {
            return Ok(None);
        }
        crate::report_holds::report_holds(id, level, receipt, report);
        Ok(Some(Decision::Holds(rid)))
    }
}

fn more_failures(count: usize) -> String {
    if count > 1 { format!(" and {} more", count - 1) } else { String::new() }
}
