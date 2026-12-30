use crate::prove::Run;
use crate::selection::Selection;
use cjin_cases::TestCase;
use cjin_report::Report;
use cjin_runner::RunFault;

impl Run<'_> {
    pub(crate) fn list(&mut self, selections: &[(String, String, &Selection)], report: &mut Report) -> Result<Option<String>, RunFault> {
        let (without_level, wanted, feedback) = self.want_listings(selections)?;
        self.start_table_watch([&wanted, &feedback], selections, report)?;
        let configs = self.unlisted_configs(&wanted);
        let feedback_configs = self.unlisted_configs(&feedback);
        if configs.is_empty() && feedback_configs.is_empty() {
            return Ok(None);
        }
        let (mut tests, relisted, ignored, mut refused) = self.discover_listings(&configs, selections)?;
        self.take_listing_faults(&mut refused, report);
        let stopped = self.keep_listings(&configs, &mut refused, &relisted)?;
        let (stop_source, gone) = self.take_unlisted(selections, &mut refused, report).unzip();
        let cut = stopped.is_some();
        if !cut {
            tests.extend(self.list_feedback(&feedback_configs, report));
        }
        self.ignored.extend(ignored.iter().cloned());
        if self.ask.include_ignored {
            tests.extend(ignored.iter().filter_map(|test| configs.iter().find_map(|runner| TestCase::parse(test, runner))));
        }
        self.mark_listed(&configs, &refused, cut);
        let classified = self.classify_listed(tests, &configs, &feedback_configs, &without_level, report);
        self.listing_cut.fatal_source = refused.fatal_source;
        self.listing_cut.stop_source = stop_source;
        if !cut {
            self.listing_cut.visited = refused.visited;
        }
        self.cut_listing(stopped, gone.as_ref(), classified, selections, report)?;
        report.findings.extend(self.empty_declared());
        Ok(gone)
    }
}
