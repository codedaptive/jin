use crate::watch_work::WatchWork;
use crate::Proved;
use cjin_report::Report;
use cjin_runner::RunFault;

impl WatchWork {
    pub(super) fn finish_placement(&mut self, proved: &Proved, report: &mut Report) -> Result<(), RunFault> {
        let build = self.placement_build.take();
        if let Some(stop) = self.placement.take() {
            let kept = crate::saved_work::saved_work(proved.listings_saved, &report.ran);
            crate::listing_placement::listing_placement(build, Ok(Some(stop)), self.told, kept, report)?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "finish_placement_tests.rs"]
mod tests;
