use cjin_report::Report;

pub(crate) fn told_stop(report: &mut Report) {
    if report.exit == 5 && report.stop_line.is_none() {
        report.stop_line = report.findings.pop();
    }
}
