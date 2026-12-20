use cjin_report::Report;

pub(crate) fn stop_ending(reason: &str, report: &mut Report) -> bool {
    let line = if reason.contains("because Jin was told to stop") {
        format!("Jin was told to stop; 0 runs ended. Run the same command again to do the work. {reason}")
    } else if reason.contains("was stopped at the bound") {
        format!("the bound passed before the first test could be launched; 0 test runs started. {reason}")
    } else {
        return false;
    };
    *report = Report::default();
    report.exit = 5;
    report.total_unknown = true;
    report.not_run.push(line);
    true
}
