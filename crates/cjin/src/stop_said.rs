use crate::stop_line::stop_line;

pub(crate) fn stop_said(kept: bool) -> Option<String> {
    if !cjin_runner::stop_requested() {
        return None;
    }
    stop_line(&crate::STOP_SAID, usize::try_from(cjin_runner::runs_ended()).unwrap_or(usize::MAX), kept)
}
