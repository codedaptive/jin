use crate::record_fault::record_fault;
use crate::wide_reason::TING;
use crate::Proved;
use cjin_report::Report;

pub(crate) fn keep_build(error: Option<String>, result: &mut Result<Proved, String>, report: &mut Report) {
    let (Some(error), Err(restart)) = (error, result) else { return };
    let build = error.trim_start_matches(TING);
    if !build.starts_with("1:") || crate::stopped::stopped(restart) {
        return;
    }
    record_fault(report, restart);
    *restart = build.to_owned();
}
