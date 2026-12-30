use super::{decide, publish};
use crate::apply_watch_decision::apply_watch_decision;
use crate::failed_fault::failed_fault;
use crate::watch_decision::WatchDecision;
use crate::watch_work::WatchWork;
use cjin_cases::cannot_watch_fault;
use cjin_discovery::{MissingStore, StagedListing};
use cjin_report::Report;
use cjin_rows::WatchJudge;
use cjin_runner::RunFault;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

impl WatchWork {
    pub(super) fn settle_window(
        &mut self, watch: (&dyn WatchJudge, Duration), missing: &MissingStore, report: &mut Report,
        listing_end: Option<Instant>, listings: &[StagedListing],
    ) -> Result<(WatchDecision, BTreeMap<usize, String>, bool), RunFault> {
        let decision = match decide(self, watch, report, listing_end, listings) {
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
        if !saved || decision.told {
            report.receipt_to_write |= !saved && !self.receipts.is_empty();
            self.receipts.clear();
        }
        Ok((decision, withdrawn, saved))
    }
}
