use crate::prove::Run;
use crate::selection::Selection;
use cjin_report::Report;
use cjin_runner::RunFault;

impl Run<'_> {
    pub(crate) fn place_after_listing(
        &mut self, gone: &mut Option<String>, picks: &[(String, String, Selection)], report: &mut Report,
    ) -> Result<bool, RunFault> {
        let placement = self.check_placement(report);
        if let Ok(Some(stop)) = &placement {
            self.placement_cut(stop.clone(), picks, report)?;
        }
        let told = self.told.is_some();
        *gone = crate::listing_placement::listing_placement(
            gone.take(), placement, told,
            crate::saved_work::saved_work(
                crate::root_listings_saved::root_listings_saved(self.world.config, &self.missing.saved_listings()),
                &report.ran,
            ),
            report,
        )?;
        Ok(told)
    }
}
