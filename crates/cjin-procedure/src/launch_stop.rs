use crate::bound_call_line::bound_call_line;
use cjin_report::{Report, StopKind};
use cjin_runner::{RunFault, StopKind as RunStop};

pub(crate) fn launch_stop(report: &mut Report, result: &Result<(), RunFault>, launched: usize, unlisted: &[String]) {
    let Err(RunFault::Stopped(kind, _)) = result else { return };
    let ending = if *kind == RunStop::Bound { StopKind::Bound } else { StopKind::Told };
    if report.stop_kind.contains(&ending) {
        return;
    }
    if ending == StopKind::Bound {
        bound_call_line(report, launched, unlisted);
    }
    report.stop_kind.insert(ending);
}
