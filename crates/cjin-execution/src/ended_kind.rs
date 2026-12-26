use cjin_runner::StopKind;
use cjin_tracer::Traced;

pub(super) fn ended_kind(run: &Traced, by_bound: bool) -> Option<StopKind> {
    kind(run.refused, run.told, cjin_runner::launch_refused(), cjin_runner::run_ended_by(by_bound))
}

fn kind(refused: bool, told: bool, at_launch: Option<StopKind>, at_end: Option<StopKind>) -> Option<StopKind> {
    if refused {
        return Some(at_launch.unwrap_or(StopKind::Refused));
    }
    at_end.or(told.then_some(StopKind::Ended))
}

#[cfg(test)]
#[path = "ended_kind_tests.rs"]
mod tests;
