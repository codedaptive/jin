use cjin_report::Report;

pub(crate) fn late_ending(report: &mut Report, told: bool) -> i32 {
    if report.faults_outrank() {
        return 4;
    }
    if report.late_faults.is_empty() {
        return 0;
    }
    report.stop_line = Some(if told {
        crate::told_line::told_line("", 0).trim_end().to_owned()
    } else {
        format!("{}.", cjin_report::ENDING_STARTS[1])
    });
    5
}

#[cfg(test)]
#[path = "late_ending_tests.rs"]
mod tests;
