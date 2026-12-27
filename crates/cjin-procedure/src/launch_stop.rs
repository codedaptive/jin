use crate::bound_call_line::bound_call_line;
use crate::no_progress_met::no_progress_met;
use cjin_report::{BoundLeft, Report, StopKind};
use cjin_runner::{RunFault, StopKind as RunStop};

pub(crate) fn launch_stop(report: &mut Report, result: &Result<(), RunFault>, launched: usize, unlisted: &[String]) {
    let ending = match result {
        Err(RunFault::Stopped(RunStop::Bound, _)) => StopKind::Bound,
        Err(RunFault::Stopped(..)) => StopKind::Told,
        Ok(()) if report.bound_left != BoundLeft::default() && !no_progress_met(report) => StopKind::Bound,
        _ => return,
    };
    if report.stop_kind.contains(&ending) {
        return;
    }
    if ending == StopKind::Bound {
        bound_call_line(report, launched, unlisted);
    }
    report.stop_kind.insert(ending);
}
