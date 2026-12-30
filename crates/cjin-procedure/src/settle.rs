use crate::apply_watch_decision::apply_watch_decision;
use crate::flush_receipts::flush_receipts;
use crate::root_listings_saved::root_listings_saved;
use crate::watch_decision::WatchDecision;
use crate::watch_work::WatchWork;
use crate::{Proved, World};
use cjin_discovery::MissingStore;
use cjin_report::{Ran, Report, StopKind};
use cjin_rows::WatchJudge;
use cjin_runner::RunFault;
use cjin_store::History;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

impl WatchWork {
    pub(crate) fn settle(
        &mut self, watch: Option<(&dyn WatchJudge, Duration)>, world: &World, missing: &MissingStore,
        proved: &mut Proved, report: &mut Report, told: bool,
    ) -> Result<(), RunFault> {
        let Some((watcher, window)) = watch else { return Ok(()) };
        self.told |= told || report.stop_kind.contains(&StopKind::Told) || cjin_runner::stop_requested();
        report.told |= self.told;
        if retryable_read(missing, report) {
            self.receipts.clear();
            return Ok(());
        }
        let entries = std::mem::take(&mut self.receipts);
        let listings = missing.take_staged_listings();
        if listings.is_empty() && report.ran.iter().all(|run| run.staged_run.is_none()) {
            if self.told { return Ok(()); }
            return flush_receipts(world, missing, entries, &BTreeSet::new(), report);
        }
        let decision = decide(watcher, window, &report.ran, missing.latest_listing_end(), self.told);
        self.told = decision.told;
        report.told |= decision.told;
        let result = publish(missing, &decision, &report.ran, &listings);
        let withdrawn = apply_watch_decision(report, &decision, matches!(result, Ok(true)));
        if !result? {
            report.receipt_to_write |= !entries.is_empty();
            return Ok(());
        }
        if decision.told || decision.lost { return Ok(()); }
        let sources: Vec<_> = listings.into_iter().map(|(_, source)| source).collect();
        self.listings_saved += root_listings_saved(world.config, &sources);
        proved.listings_saved = self.listings_saved + root_listings_saved(world.config, &missing.saved_listings());
        flush_receipts(world, missing, entries, &withdrawn, report)
    }
}

fn retryable_read(missing: &MissingStore, report: &Report) -> bool {
    missing.unusable() && !missing.save_failed() && missing.read_budget_passed() && report.ran.is_empty() && !report.told
}

fn decide(
    watcher: &dyn WatchJudge, window: Duration, ran: &[Ran], listing_end: Option<Instant>, told: bool,
) -> WatchDecision {
    if told {
        return WatchDecision { told: true, ..WatchDecision::default() };
    }
    let deadline = settle_deadline(ran, listing_end, window);
    let reports = watcher.drain_until(deadline.unwrap_or_else(Instant::now));
    let decision = WatchDecision::judge(watcher, ran, &reports);
    if cjin_runner::stop_requested() {
        return WatchDecision { told: true, ..WatchDecision::default() };
    }
    decision
}

#[cfg(test)]
#[path = "settle_tests.rs"]
mod settle_tests;

fn settle_deadline(ran: &[Ran], listing_end: Option<Instant>, window: Duration) -> Option<Instant> {
    let latest = ran.iter().map(|run| {
        let elapsed = run.ended_at.duration_since(run.started).unwrap_or_default();
        run.started_monotonic.checked_add(elapsed).unwrap_or(run.started_monotonic)
    }).chain(listing_end).max()?;
    Some(latest.checked_add(window).unwrap_or(latest))
}

fn publish(
    missing: &MissingStore, decision: &WatchDecision, ran: &[Ran], listings: &[(String, String)],
) -> Result<bool, String> {
    missing.settle_staged(|store| {
        let mut withdrawn = BTreeSet::new();
        for id in ran.iter().filter_map(|run| run.staged_run.as_deref()) {
            if decision.withdraw(id) && withdrawn.insert(id) {
                store.withdraw_run(id)?;
            }
        }
        if decision.told || decision.lost {
            for (id, _) in listings {
                store.withdraw_listing(id)?;
            }
        }
        if decision.told { Ok(()) } else { store.settle_call() }
    })
}
