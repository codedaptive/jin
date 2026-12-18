use cjin_report::Report;

pub(super) fn told_to_stop(report: &mut Report, ended: usize) {
    report.findings.push(format!(
        "cjin was told to stop: it ended {ended} runs and launched nothing more; what finished is saved."
    ));
    report.exit = crate::stop_exit::stop_exit(report.exit, true, report.refusal.as_deref().unwrap_or(""));
}
