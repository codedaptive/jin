use super::{bound::Bound, bound_cut::bound_cut, work_left::work_left, ProveArgs};
use cjin_report::Report;
use cjin_runner::RunFault;

pub(super) fn prune_bound(
    pruned: Result<(), RunFault>, report: &mut Report, args: &ProveArgs, bound: &Bound, stopped: usize,
) -> Result<(), RunFault> {
    let Err(error) = pruned else { return Ok(()) };
    let cause = bound_cut(error, 0, true)?;
    if report.exit == 5 {
        report.findings.push(cause);
    } else {
        work_left(report, cause, args, bound, stopped);
    }
    Ok(())
}
