use cjin_report::Report;

pub(super) fn told_on_error(report: &mut Report, exit: i32, line: Option<String>) {
    if exit == 1 && line.is_none() {
        return;
    }
    let said = line.is_some();
    let line = line.map(|line| if exit == 5 { crate::repeat_said::repeat_said(&line) } else { line });
    if crate::told_finding::told_finding(report, line) && said {
        crate::told_stop::told_stop(report);
    }
}
