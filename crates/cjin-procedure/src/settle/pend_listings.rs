use crate::watch_decision::WatchDecision;
use crate::watch_work::WatchWork;
use cjin_discovery::StagedListing;
use cjin_report::Report;

impl WatchWork {
    pub(super) fn pend_listings(&self, report: &mut Report, decision: &WatchDecision, listings: &[StagedListing]) {
        if decision.told {
            return;
        }
        for listing in listings.iter().filter(|l| decision.withdraw_listing(&l.id)) {
            let pending = self.cases.get(&listing.id).into_iter().flatten()
                .filter(|case| !report.ran.iter().any(|run| run.case.id == case.id))
                .map(|case| (case.clone(), vec![listing.source.clone()])).collect();
            crate::pend_picks::pend_picks(pending, report);
        }
        report.remaining = report.pending.len();
    }
}
