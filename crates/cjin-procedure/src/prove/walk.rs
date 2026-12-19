use super::report_ignored::report_ignored;
use super::{Decision, Run};
use crate::select::Selection;
use crate::spare::spare_unlisted;
use cjin_report::Report;
use std::collections::BTreeMap;

impl Run<'_> {
    pub(super) fn walk(&mut self, report: &mut Report) -> Result<(), String> {
        let nodes = self.nodes();
        if self.ask.include_ignored && self.ask.zone.is_some() && !self.ask.plan {
            let inventory = Selection { all: Some("list ignored tests in the named zone".into()), ..Selection::default() };
            let requests: Vec<_> = self.scope.changed.keys().map(|(id, level)| (id.clone(), level.clone(), &inventory)).collect();
            self.list(&requests, report)?;
        }
        let mut reaches = BTreeMap::new();
        if self.scope.wide.is_none() && !self.scope.zones.is_empty() {
            report.findings.push("Ting cannot yet tell whether the change reaches a zone's public interface.".into());
        }
        for (id, levels) in &nodes {
            for level in levels {
                let mut decision = self.decide(id, level, report)?;
                if let Decision::Picked(picked) = &mut decision {
                    let omitted = crate::left_out_picks::left_out_picks(self.world, &self.scope, id, level, picked)?;
                    self.left.entry((id.clone(), level.clone())).or_default().extend(omitted.iter().map(|(_, path)| path.clone()));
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
        self.uncovered = crate::refuse_uncovered::refuse_uncovered(self.world, &self.scope, report)?;
        if self.ask.plan {
            report_ignored(self, report)?;
            self.report_plan(report)?;
            return self.check_placement();
        }
        let picks: Vec<(String, String, Selection)> = self.decided.iter()
            .filter_map(|((id, level), d)| match d { Decision::Picked(s) => Some((id.clone(), level.clone(), s.clone())), _ => None })
            .collect();
        let borrowed: Vec<(String, String, &Selection)> = picks.iter().map(|(i, l, s)| (i.clone(), l.clone(), s)).collect();
        self.list(&borrowed, report)?;
        report_ignored(self, report)?;
        self.check_placement()?;
        if !self.ask.include_ignored {
            for (id, level, picked) in &picks {
                let key = (id.clone(), level.clone());
                let changed = self.scope.changed.get(&key).map(|c| c.files.as_slice()).unwrap_or_default();
                self.forget_reached(picked, &reaches[&key], changed, id, level)?;
            }
        }
        self.run_nodes(&nodes, report)
    }
}
