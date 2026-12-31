use crate::prove::Run;
use crate::refuse_uncovered::refuse_uncovered;
use cjin_report::Report;
use cjin_runner::RunFault;
use std::collections::BTreeSet;

impl Run<'_> {
    pub(crate) fn settle_uncovered(&mut self, report: &mut Report) -> Result<(), RunFault> {
        if self.uncovered.is_some() && self.deferred.is_empty() {
            return Ok(());
        }
        let only: Option<BTreeSet<String>> = self.uncovered.is_some().then(|| self.deferred.keys().cloned().collect());
        let (known, deferred) = refuse_uncovered(
            self.world, &self.scope, report, &|test| self.reach_listed(test), only.as_ref(),
        )?;
        report.total_unknown |= only.is_some() && !deferred.is_empty();
        self.known_uncovered.extend(known);
        self.uncovered = Some(self.known_uncovered.iter().chain(deferred.values()).cloned().collect());
        self.deferred = deferred;
        Ok(())
    }
}
