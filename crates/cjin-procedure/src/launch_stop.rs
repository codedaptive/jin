use crate::bound_call_line::bound_call_line;
use crate::no_progress_met::no_progress_met;
use cjin_report::{Report, StopKind};
use cjin_runner::{RunFault, StopKind as RunStop};

pub(crate) fn launch_stop(
    report: &mut Report, result: &Result<(), RunFault>, launched: usize, unlisted: &[String], saved: bool,
) {
    let ending = match result {
        Err(RunFault::Stopped(RunStop::Bound, _)) => StopKind::Bound,
        Err(RunFault::Stopped(RunStop::PassedOver, _)) => {
            if !report.stop_kind.contains(&StopKind::PassedOver) && !report.stop_kind.contains(&StopKind::Bound) {
                crate::stop_ending::stop_ending(StopKind::PassedOver, "", unlisted, launched, 0, saved, report);
            }
            return;
        }
        Err(RunFault::Stopped(..)) => StopKind::Told,
        Ok(()) if report.bound_left_work() && !no_progress_met(report) => StopKind::Bound,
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

#[cfg(test)]
#[path = "launch_stop_tests.rs"]
mod tests;
