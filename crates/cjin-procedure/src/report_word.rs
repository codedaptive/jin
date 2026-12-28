use crate::walk::Walk;
use crate::walk_step::WalkStep;
use cjin_report::{Report, StopKind};

impl Walk<'_> {
    pub(crate) fn report_word(
        &self, report: &mut Report, id: &str, word: &str, receipt: Option<cjin_store::Receipt>, why: Option<String>,
    ) -> WalkStep {
        let why = match (receipt, why) {
            (Some(receipt), None) if receipt.complete => {
                report.receipts.push(format!("{id} {word}: receipt {} holds (every test, {} tests).", &receipt.id()[..12], receipt.tests.len()));
                report.held += receipt.tests.len();
                report.inventory += receipt.tests.len();
                return WalkStep::Next;
            }
            (Some(receipt), None) => format!(
                ": its receipt {} is partial: it holds {} tests; the rest are not proven",
                &receipt.id()[..12], receipt.tests.len(),
            ),
            (_, why) => why.unwrap_or_default(),
        };
        let line = format!("not proven: {id} {word}{why}. prove --level {word} proves it.");
        if let Some(line) = report.real_stop(StopKind::NotProven, line) {
            report.findings.push(line);
        }
        WalkStep::Miss
    }
}
