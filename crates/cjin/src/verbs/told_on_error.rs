use cjin_report::Report;

pub(super) fn told_on_error(report: &mut Report, exit: i32, line: Option<String>) {
    if exit == 1 && line.is_none() {
        return;
    }
    let said = line.is_some();
    if crate::told_finding::told_finding(report, line) && said {
        crate::told_stop::told_stop(report);
    }
}
