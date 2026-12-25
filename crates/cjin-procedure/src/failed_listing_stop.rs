use crate::result_stop::result_stop;
use cjin_report::Report;

pub(crate) fn failed_listing_stop(report: &mut Report, failure: &str) {
    let said = report.findings.iter().position(|line| {
        line.split_once(": ").is_some_and(|(_, text)| text.strip_prefix("1:").unwrap_or(text) == failure)
    });
    if let Some(at) = said {
        report.findings.remove(at);
    }
    result_stop(report, failure);
}
