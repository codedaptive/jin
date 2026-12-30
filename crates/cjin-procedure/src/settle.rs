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
        let decision = decide(watcher, window, report, missing.latest_listing_end(), self.told)?;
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
    watcher: &dyn WatchJudge, window: Duration, report: &mut Report, listing_end: Option<Instant>, told: bool,
) -> Result<WatchDecision, RunFault> {
    if told {
        return Ok(WatchDecision { told: true, ..WatchDecision::default() });
    }
    let Some(deadline) = settle_deadline(&report.ran, listing_end, window) else {
        apply_watch_decision(report, &WatchDecision::default(), false);
        report.receipt_written = Some(false);
        let fault = cjin_cases::ToolFault::new("cannot-watch", "The same command with a shorter settle_ms");
        report.add_fault(fault.clone());
        return Err(RunFault::Failed(fault.error("the watch settlement deadline is outside the clock's range")));
    };
    let reports = watcher.drain_until(deadline);
    let decision = WatchDecision::judge(watcher, &report.ran, &reports);
    if cjin_runner::stop_requested() {
        return Ok(WatchDecision { told: true, ..WatchDecision::default() });
    }
    Ok(decision)
}

#[cfg(test)]
#[path = "settle_tests.rs"]
mod settle_tests;

fn settle_deadline(ran: &[Ran], listing_end: Option<Instant>, window: Duration) -> Option<Instant> {
    let mut latest = listing_end;
    for run in ran {
        let elapsed = run.ended_at.duration_since(run.started).ok()?;
        let end = run.started_monotonic.checked_add(elapsed)?;
        latest = latest.max(Some(end));
    }
    latest?.checked_add(window)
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
