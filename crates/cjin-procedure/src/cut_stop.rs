use crate::prove::Run;
use cjin_report::Report;
use cjin_runner::RunFault;

impl Run<'_> {
    pub(crate) fn cut_stop(&mut self, nodes: &[(String, Vec<String>)], cut: RunFault, report: &mut Report) -> RunFault {
        if let Some(source) = &self.listing_cut.fatal_source {
            self.skipped_listings.insert(source.clone());
            self.unkept_listings.remove(source);
        }
        match self.report_unlistable(nodes, report) {
            Ok(()) => cut,
            Err(error) => error,
        }
    }
}
