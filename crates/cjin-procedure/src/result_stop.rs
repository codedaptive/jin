use crate::listing_stop::listing_stop;
use cjin_report::Report;

pub(crate) fn result_stop(report: &mut Report, text: &str) {
    let mut lines: Vec<&str> = text.lines().collect();
    let Some(stop) = lines.pop() else { return };
    for line in lines {
        if report.stop_line.as_deref() != Some(line) && !report.findings.iter().any(|finding| finding == line) {
            report.findings.push(line.to_owned());
        }
    }
    listing_stop(report, stop.to_owned());
}
