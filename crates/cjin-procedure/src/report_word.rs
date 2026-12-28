use crate::step::Step;
use crate::walk::Walk;
use cjin_report::{Report, StopKind};

impl Walk<'_> {
    pub(crate) fn report_word(
        &self, report: &mut Report, id: &str, word: &str, receipt: Option<cjin_store::Receipt>, why: Option<String>,
    ) -> Step {
        let uncovered = self.uncovered.contains(id);
        let why = why.or_else(|| uncovered.then(|| ": a changed file in it no runner covers".into()));
        let why = match (receipt, why) {
            (Some(receipt), None) if receipt.complete => {
                report.receipts.push(format!("{id} {word}: receipt {} holds (every test, {} tests).", &receipt.id()[..12], receipt.tests.len()));
                report.held += receipt.tests.len();
                report.inventory += receipt.tests.len();
                return Step::Next;
            }
            (Some(receipt), None) => format!(
                ": its receipt {} is partial: it holds {} tests; the rest are not proven",
                &receipt.id()[..12], receipt.tests.len(),
            ),
            (_, why) => why.unwrap_or_default(),
        };
        let next = if uncovered {
            "Fix: declare a runner whose roots hold the file, or add its folder to a runner's roots in jin.toml.".to_owned()
        } else {
            format!("prove --level {word} proves it.")
        };
        let line = format!("not proven: {id} {word}{why}. {next}");
        if let Some(line) = report.real_stop(StopKind::NotProven, line) {
            report.findings.push(line);
        }
        Step::Miss
    }
}
