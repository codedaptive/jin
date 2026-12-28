use super::bound::Bound;
use cjin_procedure::{Proved, PruneCut};
use cjin_report::Report;
use cjin_runner::RunFault;
use std::sync::atomic::Ordering;

pub(super) fn proof_pruned(
    pruned: Result<(), PruneCut>, report: &mut Report, bound: &Bound, proved: &Proved, refused: bool,
) -> Result<(), RunFault> {
    let Err(PruneCut::Bound) = pruned else { return crate::prune_ended::prune_ended(pruned) };
    bound.told(proved.stopped, report);
    let kept = crate::ending_kept::ending_kept(report, crate::SAVE_LOST.load(Ordering::SeqCst), refused);
    report.complete_ending(kept, proved.launched);
    Ok(())
}
