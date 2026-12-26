use super::{bound::Bound, bound_lines::bound_lines, repeat_line::repeat_line, work_left::work_left, ProveArgs};
use cjin_cases::ToolFault;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};

pub(super) fn prune_bound(
    pruned: Result<(), RunFault>, report: &mut Report, args: &ProveArgs, bound: &Bound, stopped: usize, ending_set: bool,
) -> Result<(), RunFault> {
    let Err(error) = pruned else { return Ok(()) };
    let RunFault::Stopped(StopKind::Bound, text) = &error else { return Err(error) };
    let (faults, said) = bound_lines(text);
    for fault in faults.into_iter().filter_map(ToolFault::from_text) {
        report.add_fault(fault);
    }
    let cause = said.join("\n");
    if ending_set {
        report.findings.push(cause);
        return Ok(());
    }
    if let Some(repeat) = repeat_line(args, report) {
        report.findings.retain(|line| *line != repeat);
    }
    work_left(report, cause, args, bound, stopped);
    Ok(())
}
