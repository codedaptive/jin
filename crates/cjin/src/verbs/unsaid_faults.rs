use cjin_report::Report;

pub(super) fn unsaid_faults(report: &Report, said: &[&str]) -> Vec<String> {
    report.late_faults.iter()
        .map(|late| late.fault.line())
        .filter(|line| !said.iter().any(|text| text.contains(line)))
        .collect()
}
