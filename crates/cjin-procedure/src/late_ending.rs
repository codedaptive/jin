use cjin_report::{repeat_said, told_stop_line, Report};

pub(crate) fn late_ending(report: &mut Report, told: bool, unproven: bool) -> i32 {
    if unproven {
        let line = told_stop_line(0);
        if told && !report.findings.contains(&line) {
            report.findings.push(line);
        }
        return 1;
    }
    if report.faults_outrank() {
        return 4;
    }
    if !told {
        return 0;
    }
    report.stop_line = Some(repeat_said(&told_stop_line(0)));
    5
}

#[cfg(test)]
#[path = "late_ending_tests.rs"]
mod tests;
