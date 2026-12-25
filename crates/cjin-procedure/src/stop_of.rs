use crate::is_ting_wait_line::is_ting_wait_line;
use cjin_report::StopKind;

pub(crate) fn stop_of(error: &str) -> Option<StopKind> {
    if cjin_runner::ended_by_stop(error) {
        return Some(StopKind::Told);
    }
    (cjin_runner::at_bound(error) || is_ting_wait_line(error)).then_some(StopKind::Bound)
}
