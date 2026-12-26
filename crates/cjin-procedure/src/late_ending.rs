use cjin_report::{told_stop_line, Report};

pub(crate) fn late_ending(report: &mut Report, unproven: bool) {
    if !unproven {
        report.told_ending(0);
        return;
    }
    report.exit = 1;
    if report.told {
        report.add_finding(told_stop_line(0));
    }
}

#[cfg(test)]
#[path = "late_ending_tests.rs"]
mod tests;
