use crate::apply_watch_decision::apply_watch_decision;
use crate::failed_fault::failed_fault;
use crate::flush_receipts::flush_receipts;
use crate::root_listings_saved::root_listings_saved;
use crate::watch_decision::WatchDecision;
use crate::watch_work::WatchWork;
use crate::{Proved, World};
use cjin_cases::cannot_watch_fault;
use cjin_discovery::{MissingStore, StagedListing};
use cjin_report::{Ran, Report, StopKind};
use cjin_rows::{written_name, CannotWatch, Row, WatchJudge, WatchReport, LIST};
use cjin_runner::RunFault;
use cjin_store::History;
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

#[path = "settle_listings.rs"]
mod settle_listings;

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
            return Ok(());
        }
        self.closed = true;
        if self.cut.is_none() {
            self.at_bound();
        }
        let mut listings = missing.take_staged_listings();
        let folders = |root: &str| {
            let mut rows = world.rows.list_rows(root);
            if !rows.iter().any(|row| row.kind == LIST && row.name == written_name(root)) {
                rows.push(world.rows.now(LIST, written_name(root)));
            }
            rows
        };
        let (decision, withdrawn, saved) = self.settle_window(
            watch, missing, report, missing.latest_listing_end(), &mut listings, folders,
        )?;
        let blocked = self.settle_listings(world, missing, report, &decision, listings, saved);
        proved.listings_saved = self.listings_saved + root_listings_saved(world.config, &missing.saved_listings());
        if let Some(stop) = self.placement.take() {
            let kept = crate::saved_work::saved_work(proved.listings_saved, &report.ran);
            crate::listing_placement::listing_placement(None, Ok(Some(stop)), self.told, kept, report)?;
        }
        flush_receipts(world, missing, std::mem::take(&mut self.receipts), &withdrawn, &blocked, report)
    }

    fn settle_window(
        &mut self, watch: (&dyn WatchJudge, Duration), missing: &MissingStore, report: &mut Report,
        listing_end: Option<Instant>, listings: &mut [StagedListing], folders: impl Fn(&str) -> Vec<Row>,
    ) -> Result<(WatchDecision, BTreeMap<usize, String>, bool), RunFault> {
        let decision = match decide(self, watch, report, listing_end, listings, folders) {
            Ok(decision) => decision,
            Err(refusal) => {
                let error = cannot_watch_fault(&refusal);
                report.add_fault(failed_fault(&error).0);
                if let Err(failure) = publish(missing, None, &report.ran, listings) {
                    report.add_fault(failed_fault(&failure).0);
                }
                self.receipts.clear();
                apply_watch_decision(report, &WatchDecision::default(), false);
                report.receipt_written = Some(false);
                report.receipt_to_write = false;
                return Err(RunFault::Failed(error));
            }
        };
        self.told = decision.told;
        report.told |= decision.told;
        let result = if listings.is_empty() && report.ran.iter().all(|run| run.staged_run.is_none()) {
            Ok(true)
        } else {
            publish(missing, Some(&decision), &report.ran, listings)
        };
        self.pend_listings(report, &decision, listings);
        let withdrawn = apply_watch_decision(report, &decision, matches!(result, Ok(true)));
        let saved = result?;
        if !saved || decision.told || decision.lost {
            report.receipt_to_write |= !saved && !self.receipts.is_empty();
            self.receipts.clear();
        }
        Ok((decision, withdrawn, saved))
    }
}

fn retryable_read(missing: &MissingStore, report: &Report) -> bool {
    missing.unusable() && !missing.save_failed() && missing.read_budget_passed() && report.ran.is_empty() && !report.told
}

fn decide(
    work: &WatchWork, (watcher, window): (&dyn WatchJudge, Duration), report: &Report, listing_end: Option<Instant>,
    listings: &mut [StagedListing], folders: impl Fn(&str) -> Vec<Row>,
) -> Result<WatchDecision, CannotWatch> {
    if work.told || (report.ran.is_empty() && listing_end.is_none()) {
        return Ok(WatchDecision { told: work.told, ..Default::default() });
    }
    let Some(deadline) = settle_deadline(&report.ran, listing_end, work.cut, window) else {
        return Ok(WatchDecision { lost: true, ..Default::default() });
    };
    let reports = watcher.drain_until(deadline);
    for report in &reports {
        if let WatchReport::CannotWatch { folder, cause, .. } = report {
            return Err(CannotWatch { folder: folder.clone(), cause: cause.clone() });
        }
    }
    let mut decision = WatchDecision::judge(watcher, &report.ran, &reports);
    decision.judge_listings(watcher, listings, &reports, folders);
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
        let mut withdrawn = BTreeSet::new();
        let runs = ran.iter().filter_map(|run| run.staged_run.as_deref())
            .filter(|&id| decision.is_none_or(|d| d.withdraw(id)) && withdrawn.insert(id))
            .map(|id| store.withdraw_run(id));
        let listings = listings.iter().filter(|listing| decision.is_none_or(|d| d.withdraw_listing(&listing.id)))
            .map(|listing| store.withdraw_listing(&listing.id));
        let withdrawals = runs.chain(listings);
        if decision.is_none_or(|d| d.told || d.lost) {
            return withdrawals.fold(Ok(()), Result::and);
        }
        for withdrawal in withdrawals {
            withdrawal?;
        }
        store.settle_call()
    })
}

#[cfg(test)]
#[path = "settle_tests.rs"]
mod settle_tests;
