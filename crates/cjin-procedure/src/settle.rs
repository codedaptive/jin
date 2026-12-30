use crate::flush_receipts::flush_receipts;
use crate::root_listings_saved::root_listings_saved;
use crate::watch_decision::WatchDecision;
use crate::watch_work::WatchWork;
use crate::{Proved, World};
use cjin_discovery::{MissingStore, StagedListing};
use cjin_report::{Ran, Report, StopKind};
use cjin_rows::{CannotWatch, WatchJudge, WatchReport};
use cjin_runner::RunFault;
use cjin_store::History;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

mod finish_placement;
mod pend_listings;
#[path = "settle_listings.rs"]
mod settle_listings;
mod settle_window;
mod spoiled_listing;

impl WatchWork {
    pub(crate) fn settle(
        &mut self, watch: Option<(&dyn WatchJudge, Duration)>, world: &World, missing: &MissingStore,
        proved: &mut Proved, report: &mut Report, told: bool,
    ) -> Result<(), RunFault> {
        let Some(watch) = watch.filter(|_| !self.closed) else { return Ok(()) };
        self.told |= told || report.stop_kind.contains(&StopKind::Told) || cjin_runner::stop_requested();
        report.told |= self.told;
        if retryable_read(missing, report) {
            self.receipts.clear();
            return self.finish_placement(proved, report);
        }
        self.closed = true;
        if self.cut.is_none() {
            self.at_bound();
        }
        let listings = std::mem::take(&mut self.listings);
        let window = self.settle_window(watch, missing, report, missing.latest_listing_end(), &listings);
        let settled = window.map(|(decision, withdrawn, saved)| {
            let blocked = self.settle_listings(world, missing, report, &decision, listings, saved);
            proved.listings_saved = self.listings_saved + root_listings_saved(world.config, &missing.saved_listings());
            (withdrawn, blocked)
        });
        let placement = self.finish_placement(proved, report);
        let (withdrawn, blocked) = settled?;
        placement?;
        flush_receipts(world, missing, std::mem::take(&mut self.receipts), &withdrawn, &blocked, report)
    }
}

fn retryable_read(missing: &MissingStore, report: &Report) -> bool {
    missing.unusable() && !missing.save_failed() && missing.read_budget_passed() && report.ran.is_empty() && !report.told
}

fn decide(
    work: &WatchWork, (watcher, window): (&dyn WatchJudge, Duration), report: &Report, listing_end: Option<Instant>,
    listings: &[StagedListing],
) -> Result<WatchDecision, CannotWatch> {
    if work.told || (report.ran.is_empty() && listing_end.is_none()) {
        return Ok(WatchDecision { told: work.told, ..Default::default() });
    }
    let Some(deadline) = settle_deadline(&report.ran, listing_end, work.cut, window) else {
        return Ok(WatchDecision {
            lost_runs: report.ran.iter().filter_map(|run| run.staged_run.clone()).collect(),
            lost_listings: listings.iter().map(|listing| listing.id.clone()).collect(),
            ..Default::default()
        });
    };
    let reports = watcher.drain_until(deadline);
    for report in &reports {
        if let WatchReport::CannotWatch { folder, cause, .. } = report {
            return Err(CannotWatch { folder: folder.clone(), cause: cause.clone() });
        }
    }
    let mut decision = WatchDecision::judge(watcher, &report.ran, &reports);
    decision.judge_listings(watcher, listings, &reports);
    if cjin_runner::stop_requested() {
        return Ok(WatchDecision { told: true, ..Default::default() });
    }
    Ok(decision)
}

fn settle_deadline(ran: &[Ran], listing_end: Option<Instant>, cut: Option<Instant>, window: Duration) -> Option<Instant> {
    let last = ran.iter().map(|run| run.ended_monotonic).max().max(listing_end)?;
    last.max(cut.unwrap_or(last)).checked_add(window)
}

fn publish(
    missing: &MissingStore, decision: Option<&WatchDecision>, ran: &[Ran], listings: &[StagedListing],
) -> Result<bool, String> {
    missing.settle_staged(|store| {
        let mut kept = false;
        let mut seen = BTreeSet::new();
        for id in ran.iter().filter_map(|run| run.staged_run.as_deref()).filter(|id| seen.insert(*id)) {
            if decision.is_none_or(|d| d.withdraw(id)) {
                store.withdraw_run(id)?;
            } else {
                kept = true;
            }
        }
        for listing in listings {
            if decision.is_none_or(|d| d.withdraw_listing(&listing.id)) {
                store.withdraw_listing(&listing.id)?;
            } else {
                kept = true;
            }
        }
        if kept {
            store.settle_call()?;
        }
        Ok(())
    })
}

#[cfg(test)]
#[path = "settle_tests.rs"]
mod settle_tests;
#[cfg(test)]
pub(super) use settle_tests::{run, LossJudge};
#[cfg(test)]
mod settle_window_tests;
#[cfg(test)]
mod pend_listings_tests;
