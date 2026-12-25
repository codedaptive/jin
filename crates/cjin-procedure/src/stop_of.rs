use cjin_report::StopKind;

pub(crate) fn stop_of(error: &str) -> Option<StopKind> {
    if cjin_runner::ended_by_stop(error) {
        return Some(StopKind::Told);
    }
    cjin_runner::at_bound(error).then_some(StopKind::Bound)
}
