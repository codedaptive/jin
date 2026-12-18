use cjin_report::Report;

pub(super) fn told_to_stop(report: &mut Report, ended: usize) {
    report.findings.push(format!(
        "cjin was told to stop: it ended {ended} runs and launched nothing more; what finished is saved."
    ));
    if report.exit == 0 && report.remaining > 0 {
        report.exit = 5;
    }
    report.exit = crate::stop_exit::stop_exit(report.exit, true);
}
