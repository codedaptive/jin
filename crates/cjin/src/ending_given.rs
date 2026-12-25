use cjin_report::{Report, ENDING_STARTS};

pub(crate) fn ending_given(report: &Report) -> bool {
    report.stop_line.iter().chain(&report.findings).any(|line| line.starts_with(ENDING_STARTS[0]))
}
