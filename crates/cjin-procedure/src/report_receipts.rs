use crate::prove::{Decision, Run};
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn report_receipts(&mut self, report: &mut Report) {
        if self.holds_reported {
            return;
        }
        self.holds_reported = true;
        for key in &self.order {
            let (id, level) = key;
            if let Some(source) = self.failed.iter().find(|source| self.scope.overlaps(id, crate::path_of::path_of(source))) {
                self.blocked_nodes.entry(id.clone()).or_insert_with(|| source.clone());
            }
            if self.blocked_nodes.contains_key(id) {
                continue;
            }
            if let Some(Decision::Holds(receipt)) = self.decided.get(key) {
                crate::report_holds::report_holds(id, level, receipt, report);
            }
        }
    }
}
