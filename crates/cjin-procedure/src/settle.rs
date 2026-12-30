use crate::apply_watch_decision::apply_watch_decision;
use crate::failed_fault::failed_fault;
use crate::flush_receipts::flush_receipts;
use crate::root_listings_saved::root_listings_saved;
use crate::watch_decision::WatchDecision;
use crate::watch_work::WatchWork;
use crate::{Proved, World};
use cjin_cases::cannot_watch_fault;
use cjin_discovery::MissingStore;
use cjin_report::{Ran, Report, StopKind};
use cjin_rows::{CannotWatch, WatchJudge, WatchReport};
use cjin_runner::RunFault;
use cjin_store::History;
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

type ReadyReceipts = (Vec<crate::queued_receipt::QueuedReceipt>, BTreeSet<usize>);

enum Window {
    Judged(WatchDecision),
    Refused(CannotWatch),
}

impl WatchWork {
    pub(crate) fn settle(
        &mut self, watch: Option<(&dyn WatchJudge, Duration)>, world: &World, missing: &MissingStore,
        proved: &mut Proved, report: &mut Report, told: bool,
    ) -> Result<(), RunFault> {
        let Some(watch) = watch else { return Ok(()) };
        self.told |= told || report.stop_kind.contains(&StopKind::Told) || cjin_runner::stop_requested();
        report.told |= self.told;
        if retryable_read(missing, report) {
            self.receipts.clear();
            return Ok(());
        }
        let listings = missing.take_staged_listings();
        let Some((entries, withdrawn)) = self.settle_window(watch, missing, report, missing.latest_listing_end(), &listings)?
            else { return Ok(()) };
        let sources: Vec<_> = listings.into_iter().map(|(_, source)| source).collect();
        self.listings_saved += root_listings_saved(world.config, &sources);
        proved.listings_saved = self.listings_saved + root_listings_saved(world.config, &missing.saved_listings());
        flush_receipts(world, missing, entries, &withdrawn, report)
    }

    fn settle_window(
        &mut self, (watcher, window): (&dyn WatchJudge, Duration), missing: &MissingStore, report: &mut Report,
        listing_end: Option<Instant>, listings: &[(String, String)],
    ) -> Result<Option<ReadyReceipts>, RunFault> {
        let entries = std::mem::take(&mut self.receipts);
        let decision = match decide(watcher, window, report, listing_end, self.told)? {
            Window::Judged(decision) => decision,
            Window::Refused(refusal) => {
                let error = cannot_watch_fault(&refusal);
                report.add_fault(failed_fault(&error).0);
                if let Err(failure) = publish(missing, None, &report.ran, listings) {
                    report.add_fault(failed_fault(&failure).0);
                }
                apply_watch_decision(report, &WatchDecision::default(), false);
                report.receipt_written = Some(false);
                report.receipt_to_write = false;
                return Err(RunFault::Failed(error));
            }
        };
        self.told = decision.told;
        report.told |= decision.told;
        if listings.is_empty() && report.ran.iter().all(|run| run.staged_run.is_none()) {
            return Ok((!self.told).then_some((entries, BTreeSet::new())));
        }
        let result = publish(missing, Some(&decision), &report.ran, listings);
        let withdrawn = apply_watch_decision(report, &decision, matches!(result, Ok(true)));
        if !result? {
            report.receipt_to_write |= !entries.is_empty();
            return Ok(None);
        }
        Ok((!decision.told && !decision.lost).then_some((entries, withdrawn)))
    }
}

fn retryable_read(missing: &MissingStore, report: &Report) -> bool {
    missing.unusable() && !missing.save_failed() && missing.read_budget_passed() && report.ran.is_empty() && !report.told
}

fn decide(
    watcher: &dyn WatchJudge, window: Duration, report: &mut Report, listing_end: Option<Instant>, told: bool,
) -> Result<Window, RunFault> {
    if told || (report.ran.is_empty() && listing_end.is_none()) {
        return Ok(Window::Judged(WatchDecision { told, ..WatchDecision::default() }));
    }
    let Some(deadline) = settle_deadline(&report.ran, listing_end, window) else {
        apply_watch_decision(report, &WatchDecision::default(), false);
        report.receipt_written = Some(false);
        let fault = cjin_cases::ToolFault::new("cannot-watch", "The same command with a shorter settle_ms");
        report.add_fault(fault.clone());
        return Err(RunFault::Failed(fault.error("the watch settlement deadline is outside the clock's range")));
    };
    let reports = watcher.drain_until(deadline);
    for report in &reports {
        if let WatchReport::CannotWatch { folder, cause, .. } = report {
            return Ok(Window::Refused(CannotWatch { folder: folder.clone(), cause: cause.clone() }));
        }
    }
    let decision = WatchDecision::judge(watcher, &report.ran, &reports);
    if cjin_runner::stop_requested() {
        return Ok(Window::Judged(WatchDecision { told: true, ..WatchDecision::default() }));
    }
    Ok(Window::Judged(decision))
}

#[cfg(test)]
#[path = "settle_tests.rs"]
mod settle_tests;

fn settle_deadline(ran: &[Ran], listing_end: Option<Instant>, window: Duration) -> Option<Instant> {
    let mut latest = listing_end;
    for run in ran {
        latest = latest.max(Some(run.ended_monotonic));
    }
    latest?.checked_add(window)
}

fn publish(
    missing: &MissingStore, decision: Option<&WatchDecision>, ran: &[Ran], listings: &[(String, String)],
) -> Result<bool, String> {
    missing.settle_staged(|store| {
        let mut withdrawn = BTreeSet::new();
        let runs = ran.iter().filter_map(|run| run.staged_run.as_deref())
            .filter(|&id| decision.is_none_or(|d| d.withdraw(id)) && withdrawn.insert(id))
            .map(|id| store.withdraw_run(id));
        let listings = listings.iter().filter(|_| decision.is_none_or(|d| d.told || d.lost))
            .map(|(id, _)| store.withdraw_listing(id));
        let withdrawals = runs.chain(listings);
        let Some(decision) = decision else {
            return withdrawals.fold(Ok(()), Result::and);
        };
        for withdrawal in withdrawals {
            withdrawal?;
        }
        if decision.told { Ok(()) } else { store.settle_call() }
    })
}
