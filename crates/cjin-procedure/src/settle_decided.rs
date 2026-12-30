use crate::prove::{Decision, Run};
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_runner::RunFault;

impl Run<'_> {
    pub(crate) fn settle_decided(&mut self, report: &mut Report) -> Result<(), RunFault> {
        let answering: Vec<String> = self.decided.values().filter_map(|d| match d { Decision::Holds { receipt, .. } => Some(receipt.clone()), _ => None }).collect();
        self.hold_results(&[], &answering)?;
        crate::store_ready::store_ready(self.missing)?;
        if !self.scope.no_ting && self.decided.iter().any(|((id, _), decision)| {
            id == ROOT && matches!(decision, Decision::Picked(_))
        }) {
            for zone in self.scope.tree.children(ROOT) {
                self.scope.zone_reach(self.world, &zone.id)?;
            }
        }
        self.settle_uncovered(report)?;
        Ok(())
    }
}
