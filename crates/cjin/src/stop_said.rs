use crate::stop_line::stop_line;

pub(crate) fn stop_said(ended: usize) -> Option<String> {
    if !cjin_runner::stop_requested() {
        return None;
    }
    stop_line(&crate::STOP_SAID, ended + cjin_ting_cli::end_watched_syncs())
}
