use super::{bound::Bound, feedback_of::feedback_of, save_outcome::save_outcome, store_feedback::store_feedback, ProveArgs};
use crate::{context::Context, ending_kept::ending_kept, may_save::may_save, store_call::StoreCall};
use cjin_cases::ToolFault;
use cjin_procedure::Proved;
use cjin_report::Report;
use cjin_store::Store;
use std::time::Instant;

#[allow(clippy::too_many_arguments)]
pub(super) fn finish_proof(
    args: &ProveArgs, bound: &Bound, first: Option<Instant>, report: &mut Report, ctx: &Context, db: &dyn Store, call: &StoreCall,
    (proved, mut cause, mut fault, build_stop): (Proved, Option<String>, Option<ToolFault>, bool), kept: &mut Option<bool>,
) -> bool {
    crate::refusal_fault::refusal_fault(report);
    super::full_reason::full_reason(args, report);
    let mut saved = false;
    let close = |report: &mut Report| bound.close(first, proved.launched, proved.stopped, proved.listings_saved, report);
    if !args.plan {
        report.feedback = feedback_of(ctx, report);
    }
    if !args.plan && may_save(report, cause.is_some(), call.refusal().is_some()) {
        let save = || save(args, db, report, &proved.faults, bound.started);
        match save_outcome(call.why_unusable(), save) {
            None => saved = true,
            Some(lost) => {
                fault = Some(ToolFault::store_not_ready());
                cause = Some(lost);
            }
        }
    }
    let failed = build_stop || cjin_report::finish::exit_code(report) == 1;
    if !failed { close(report); }
    let lost = cause.is_some();
    if let Some(fault) = fault { report.add_fault(fault); }
    if let Some(cause) = cause {
        report.findings.extend(cause.lines().map(str::to_owned));
        if !failed { report.exit = 4; }
    }
    if failed {
        report.exit = 1;
        close(report);
    }
    *kept = ending_kept(report, lost, call.refusal().is_some());
    report.complete_ending(*kept);
    saved
}

fn save(
    args: &ProveArgs, db: &dyn Store, report: &mut Report,
    faults: &cjin_store::Faults, started: Instant,
) -> Result<(), String> {
    if let Some(because) = &args.because {
        db.save_finding("full run", "", &[], because)?;
    }
    store_feedback(db, &report.feedback)?;
    super::finish::repeats(db, faults, report)?;
    super::finish::save_invocation(db, report, report.pending.len(), started)
}

#[cfg(test)]
#[path = "finish_proof_tests.rs"]
mod tests;
