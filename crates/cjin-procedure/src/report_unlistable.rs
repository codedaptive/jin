use crate::prove::Run;
use cjin_report::Report;

impl Run<'_> {
    pub(crate) fn report_unlistable(&mut self, nodes: &[(String, Vec<String>)], report: &mut Report) -> Result<(), cjin_runner::RunFault> {
        self.unlistable_nodes = self.listing_failures(nodes.iter().map(|(id, _)| id.as_str()))?;
        for (id, _) in nodes {
            let Some(sources) = self.unlistable_nodes.get(id) else { continue };
            for (source, why) in sources {
                crate::listing_stop::listing_stop(report, crate::unlistable_finding::unlistable_finding(id, source, why));
            }
            Self::block_listings(&mut self.blocked_nodes, id, sources, report);
        }
        self.report_holds(report, true)
    }
}
