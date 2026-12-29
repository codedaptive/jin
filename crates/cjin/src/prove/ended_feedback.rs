use super::{bound::Bound, feedback_of::feedback_of, store_feedback::store_feedback, ProveArgs};
use crate::{context::Context, store_call::StoreCall};
use cjin_cases::NO_PROGRESS;
use cjin_procedure::Proved;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};
use cjin_store::Store;
use std::time::Instant;

#[allow(clippy::too_many_arguments)]
pub(super) fn ended_feedback(
    args: &ProveArgs, bound: &Bound, first: Option<Instant>, report: &mut Report, ctx: &Context, db: &dyn Store, call: &StoreCall,
    proved: &Proved, error: &RunFault,
) {
    super::full_reason::full_reason(args, report);
    let counted = (matches!(error, RunFault::Stopped(StopKind::Bound, _))
        && !super::saved_progress::saved_progress(report, proved.listings_saved))
        || report.faults.iter().any(|fault| fault.reason == NO_PROGRESS);
    bound.said_first(first, report.findings.len(), proved.launched, counted, report);
    if args.plan { return; }

    report.feedback = feedback_of(ctx, report);
    if call.unusable() || (args.because.is_none() && report.feedback.is_empty()) { return; }
    if let Err(e) = call.or_missing(|| {
        if let Some(because) = &args.because {
            db.save_finding("full run", "", &[], because)?;
        }
        store_feedback(db, &report.feedback)
    }) {
        super::close_finding::close_finding(&mut report.findings, vec![format!("call not closed: {e}")]);
    }
}

#[cfg(test)]
#[path = "ended_feedback_tests.rs"]
mod tests;
