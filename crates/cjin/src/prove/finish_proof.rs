use super::{bound::Bound, feedback_of::ran_feedback, save_outcome::save_outcome, ProveArgs};
use crate::{context::Context, ending_kept::ending_kept, store_call::StoreCall};
use cjin_cases::ToolFault;
use cjin_procedure::Proved;
use cjin_report::Report;
use cjin_store::Store;
use std::sync::atomic::Ordering;
use std::time::Instant;

pub(super) fn finish_proof(
    args: &ProveArgs, bound: &Bound, report: &mut Report, ctx: &Context, db: &dyn Store, call: &StoreCall,
    (proved, mut cause, mut fault, build_stop): (Proved, Option<String>, Option<ToolFault>, bool),
) -> bool {
    crate::refusal_fault::refusal_fault(report);
    let mut kept = ending_kept(report, cause.is_some());
    let mut saved = false;
    let close = |report: &mut Report| bound.close(args, proved.launched, proved.stopped, proved.listings_saved, report);
    if kept && !args.plan {
        let save = || save(args, ctx, db, report, &proved.faults, bound.started);
        match save_outcome(call.why_unusable(), save) {
            None => saved = true,
            Some(lost) => {
                kept = false;
                crate::SAVE_LOST.store(true, Ordering::SeqCst);
                fault = ToolFault::from_text(&crate::store_not_ready::store_not_ready(&lost));
                cause = Some(lost);
            }
        }
    }
    let failed = build_stop || cjin_report::finish::exit_code(report) == 1;
    if !failed { close(report); }
    if let Some(fault) = fault { report.add_fault(fault); }
    if let Some(cause) = cause {
        report.findings.extend(cause.lines().map(str::to_owned));
        if !failed { report.exit = 4; }
    }
    if failed {
        report.exit = 1;
        close(report);
    }
    report.complete_ending(kept, proved.launched);
    saved
}

fn save(
    args: &ProveArgs, ctx: &Context, db: &dyn Store, report: &mut Report,
    faults: &cjin_store::Faults, started: Instant,
) -> Result<(), String> {
    if let Some(because) = &args.because {
        db.save_finding("full run", "", &[], because)?;
    }
    let tests: Vec<_> = report.answered.iter().map(|(case, _)| case.clone()).chain(report.ran.iter().map(|r| r.case.clone())).collect();
    report.feedback = ran_feedback(ctx, db, &report.ran, &cjin_feedback::tests_per_package(&tests))?;
    super::finish::repeats(db, faults, report)?;
    super::finish::save_invocation(db, report, report.pending.len(), started)
}

#[cfg(test)]
#[path = "finish_proof_tests.rs"]
mod tests;
