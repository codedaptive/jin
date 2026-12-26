use super::{bound::Bound, bound_lines::bound_lines, repeat_line::repeat_line, work_left::work_left, ProveArgs};
use crate::ending_kept::ending_kept;
use cjin_cases::ToolFault;
use cjin_procedure::Proved;
use cjin_report::Report;
use cjin_runner::{RunFault, StopKind};
use std::sync::atomic::Ordering;

pub(super) fn prune_bound(
    pruned: Result<(), RunFault>, report: &mut Report, args: &ProveArgs, bound: &Bound, proved: &Proved, ending_set: bool,
) -> Result<(), RunFault> {
    let Err(error) = pruned else { return Ok(()) };
    let RunFault::Stopped(StopKind::Bound, text) = &error else { return Err(error) };
    let (faults, said) = bound_lines(text);
    for line in faults {
        report.add_fault(ToolFault::from_text(line).unwrap_or_else(ToolFault::internal));
    }
    let cause = said.join("\n");
    if ending_set {
        report.findings.push(cause);
        return Ok(());
    }
    if report.remaining == 0 && !report.total_unknown {
        report.exit = cjin_report::finish::exit_code(report);
        bound.told(proved.stopped, report);
        report.complete_ending(ending_kept(report, crate::SAVE_LOST.load(Ordering::SeqCst)), proved.launched);
        return Ok(());
    }
    if let Some(repeat) = repeat_line(args, report) {
        report.findings.retain(|line| *line != repeat);
    }
    work_left(report, cause, args, bound, proved.stopped);
    report.complete_ending(ending_kept(report, crate::SAVE_LOST.load(Ordering::SeqCst)), proved.launched);
    Ok(())
}
