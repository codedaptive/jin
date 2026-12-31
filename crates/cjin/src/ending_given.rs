use cjin_report::{Report, ENDING_STARTS};

pub(crate) fn ending_given(report: &Report) -> bool {
    let held = report.held_endings.iter().map(|(_, line)| line);
    report.stop_line.iter().chain(&report.findings).chain(held).any(|line| line.starts_with(ENDING_STARTS[0]))
}
