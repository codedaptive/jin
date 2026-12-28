use crate::prove::Run;

impl Run<'_> {
    pub(crate) fn hold_results(&self, results: &[String], receipts: &[String]) -> Result<(), cjin_runner::RunFault> {
        if self.ask.plan || (results.is_empty() && receipts.is_empty()) {
            return Ok(());
        }
        self.world.store.hold_answered(results, receipts, &[]).map_err(|e| crate::store_write_fault::store_write_fault(&e))?;
        crate::store_ready::store_ready(self.missing)?;
        Ok(())
    }
}
