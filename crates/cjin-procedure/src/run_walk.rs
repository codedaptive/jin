use crate::prove::{Decision, Run};
use crate::report_ignored::report_ignored;
use crate::selection::Selection;
use cjin_nodes::ROOT;
use cjin_report::Report;
use cjin_runner::RunFault;

impl Run<'_> {
    fn nodes(&self) -> Vec<(String, Vec<String>)> {
        let mut nodes: Vec<(String, Vec<String>)> = self.scope.zones.iter().map(|z| (z.clone(), self.scope.zone_levels.clone())).collect();
        if self.scope.root {
            nodes.push((ROOT.to_string(), self.scope.repo_levels.clone()));
        }
        nodes
    }

    pub(crate) fn walk(&mut self, report: &mut Report) -> Result<(), RunFault> {
        let nodes = self.nodes();
        if !self.scope.no_ting && !self.scope.zones.is_empty() {
            report.findings.push(ting_text!(reach).into());
        }
        let reaches = self.decide_nodes(&nodes, report)?;
        self.settle_decided(report)?;
        if self.ask.plan {
            self.report_holds(report, false)?;
            report_ignored(self, report)?;
            self.report_plan(report)?;
            self.check_placement(report)?;
            return Ok(());
        }
        let picks: Vec<(String, String, Selection)> = self.decided.iter()
            .filter_map(|((id, level), d)| match d { Decision::Picked(s) => Some((id.clone(), level.clone(), s.clone())), _ => None })
            .collect();
        let borrowed: Vec<(String, String, &Selection)> = picks.iter().map(|(i, l, s)| (i.clone(), l.clone(), s)).collect();
        let mut gone = match self.list(&borrowed, report) {
            Err(cut) if self.listing_cut.end.is_some() => return Err(self.cut_stop(&nodes, cut, report)),
            listed => listed?,
        };
        let rest = self.run_listed(&nodes, &picks, &reaches, &mut gone, report);
        gone.map_or(rest, |failure| Err(RunFault::Failed(failure)))
    }
}
