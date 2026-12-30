use crate::prove::{Decision, Run};
use crate::spare::spare_unlisted;
use cjin_report::Report;
use cjin_runner::RunFault;
use std::collections::{BTreeMap, BTreeSet};

impl Run<'_> {
    pub(crate) fn decide_nodes(
        &mut self, nodes: &[(String, Vec<String>)], report: &mut Report,
    ) -> Result<BTreeMap<(String, String), BTreeSet<String>>, RunFault> {
        let mut reaches = BTreeMap::new();
        for (id, levels) in nodes {
            for level in levels {
                self.bound.at(id, level);
                let mut decision = self.decide(id, level, report)?;
                if let Decision::Picked(picked) = &mut decision {
                    let omitted = crate::left_out_picks::left_out_picks(self.world, &self.scope, id, level, picked)?;
                    if self.note_left_out_roots(id, level, picked, &mut report.findings) || !omitted.is_empty() {
                        self.no_receipt.insert((id.clone(), level.clone()));
                    }
                    report.left_out.extend(omitted);
                    let changed = self.scope.changed.get(&(id.clone(), level.clone())).map(|c| c.files.clone()).unwrap_or_default();
                    reaches.insert((id.clone(), level.clone()), picked.uncertain.keys().cloned().collect());
                    let left = spare_unlisted(self.world, &self.scope, id, picked, &self.unsettled, self.ask.include_ignored, &changed, &mut report.findings)?;
                    self.spared.insert((id.clone(), level.clone()), left);
                }
                self.decided.insert((id.clone(), level.clone()), decision);
                self.order.push((id.clone(), level.clone()));
            }
        }
        Ok(reaches)
    }
}
