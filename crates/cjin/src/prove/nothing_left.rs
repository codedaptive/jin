use cjin_report::Report;

pub(super) fn nothing_left(report: &Report) -> bool {
    report.remaining == 0 && !report.bound_left_work()
}
