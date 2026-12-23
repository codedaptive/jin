use cjin_report::Report;

pub(crate) fn listing_stop(report: &mut Report, line: String) {
    if report.stop_line.is_none() {
        report.stop_line = Some(line);
    } else if report.stop_line.as_ref() != Some(&line) && !report.findings.contains(&line) {
        report.findings.push(line);
    }
}
