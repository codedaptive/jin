use crate::stop_line::stop_line;

pub(crate) fn stop_said(ended: usize, kept: bool) -> Option<String> {
    if !cjin_runner::stop_requested() {
        return None;
    }
    stop_line(&crate::STOP_SAID, ended, kept)
}
