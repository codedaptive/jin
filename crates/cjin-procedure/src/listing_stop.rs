use cjin_report::{Report, StopKind};

pub(crate) fn listing_stop(report: &mut Report, line: String) {
    if let Some(line) = report.real_stop(StopKind::Listing, line)
        .filter(|line| report.stop_line.as_ref() != Some(line) && !report.findings.contains(line)) {
        report.findings.push(line);
    }
}
