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
        let saved = if matches!(placement, Ok(Some(_))) && report.refusal.is_some() {
            self.work.settle(self.watch, self.world, self.missing, &mut self.proved, report, told)?;
            let direct = crate::root_listings_saved::root_listings_saved(self.world.config, &self.missing.saved_listings());
            crate::saved_work::saved_work(direct + self.work.listings_saved, &report.ran)
        } else {
            false
        };
        *gone = crate::listing_placement::listing_placement(gone.take(), placement, told, saved, report)?;
        Ok(told)
    }
}
