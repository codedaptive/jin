use crate::prove::Run;

impl Run<'_> {
    pub(crate) fn hold_results(&self, results: &[String], receipts: &[String]) -> Result<(), cjin_runner::RunFault> {
        if self.ask.plan || (results.is_empty() && receipts.is_empty()) {
            return Ok(());
        }
        crate::hold_answered::hold_answered(self.world, self.missing, results, receipts)
    }
}
