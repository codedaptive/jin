use cjin_report::{BoundLeft, Report};

pub(super) fn nothing_left(report: &Report) -> bool {
    report.remaining == 0 && report.bound_left == BoundLeft::default()
}
