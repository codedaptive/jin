use super::bound::Bound;
use cjin_procedure::{Proved, PruneCut};
use cjin_report::Report;
use cjin_runner::RunFault;

pub(super) fn proof_pruned(
    pruned: Result<(), PruneCut>, report: &mut Report, bound: &Bound, proved: &Proved, kept: Option<bool>,
) -> Result<(), RunFault> {
    let Err(PruneCut::Bound) = pruned else { return crate::prune_ended::prune_ended(pruned) };
    bound.told(proved.stopped, report);
    report.complete_ending(kept);
    Ok(())
}
