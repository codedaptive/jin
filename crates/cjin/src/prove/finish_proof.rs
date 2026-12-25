use super::{bound::Bound, feedback_of::ran_feedback, save_outcome::save_outcome, ProveArgs};
use crate::{context::Context, store_call::StoreCall};
use cjin_cases::ToolFault;
use cjin_procedure::Proved;
use cjin_report::Report;
use cjin_store::Store;
use std::time::Instant;

pub(super) fn finish_proof(
    args: &ProveArgs, bound: &Bound, report: &mut Report, ctx: &Context, db: &dyn Store, call: &StoreCall,
    (proved, mut cause, mut fault, build_stop): (Proved, Option<String>, Option<ToolFault>, bool),
) -> Result<bool, String> {
    crate::refusal_fault::refusal_fault(report);
    let mut kept = super::kept::kept(report, cause.as_deref());
    let mut saved = false;
    let close = |kept, report: &mut Report| bound.close(args, proved.launched, proved.stopped, proved.listings_saved, kept, report);
    if kept && !args.plan {
        let save = || save(args, ctx, db, report, &proved.faults, bound.started);
        match save_outcome(call.why_unusable(), save, |e| call.refuse(e)) {
            Ok(None) => saved = true,
            Ok(Some(lost)) => {
                kept = false;
                crate::SAVE_LOST.store(true, std::sync::atomic::Ordering::SeqCst);
                fault = ToolFault::from_text(&crate::store_not_ready::store_not_ready(&lost));
                cause = Some(lost);
            }
            Err(refusal) if build_stop => {
                kept = false;
                report.findings.extend(refusal.trim_start_matches("4:").lines().map(str::to_owned));
            }
            Err(refusal) => {
                close(false, report);
                return Err(refusal);
            }
        }
    }
    let failed = build_stop || cjin_report::finish::exit_code(report) == 1;
    if !failed { close(kept, report); }
    if let Some(fault) = fault { report.add_fault(fault); }
    if let Some(cause) = cause {
        report.findings.extend(cause.lines().map(str::to_owned));
        if !failed { report.exit = 4; }
    }
    if failed {
        report.exit = 1;
        close(kept, report);
    }
    Ok(saved)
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
