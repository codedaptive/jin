use crate::check_one::check_one;
use crate::step::Step;
use crate::walk::Walk;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind as RunStop};
use std::collections::BTreeMap;

impl Walk<'_> {
    pub(crate) fn check_word(
        &self, report: &mut Report, id: &str, word: &str, code: &str, now: &BTreeMap<String, String>,
    ) -> Result<Step, RunFault> {
        if cjin_runner::stop_requested() { return Ok(Step::Told); }
        self.bounded.at(id, word);
        let receipt = if cjin_rows::never_equal(code) { None } else {
            self.world.store.receipt_for(id, word, code).map_err(|e| format!("4:{e}"))?
        };
        let (why, unread) = match check_one(self.world, self.store, &self.scope, id, word, receipt.as_ref(), now, &self.unsettled) {
            Ok(checked) => checked,
            Err(RunFault::Stopped(RunStop::Ended | RunStop::Refused, _)) => {
                report.told = true;
                return Ok(Step::Told);
            }
            Err(error) => {
                crate::proven_fault::proven_fault(report, error, self.base + self.bounded.now(), cjin_runner::stop_requested_at())?;
                return Ok(Step::Next);
            }
        };
        if self.store.unusable() { return Ok(Step::Told); }
        for line in unread {
            report.add_unread_line(line);
        }
        Ok(self.report_word(report, id, word, receipt, why))
    }
}
