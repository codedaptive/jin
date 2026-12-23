use cjin_report::Report;

pub(crate) fn stop_ending(reason: &str, report: &mut Report) -> bool {
    if reason.contains("because Jin was told to stop") {
        *report = Report::default();
        report.exit = 5;
        report.total_unknown = true;
        report.stop_line = Some(format!("Jin was told to stop; 0 runs ended. Run the same command again to do the work. {reason}"));
    } else if reason.contains("was stopped at the bound") {
        *report = Report::default();
        let fault = cjin_cases::ToolFault::new("no-progress", "a longer --within, or none");
        let error = fault.error(&format!("the bound passed before the first test could be launched; 0 test runs started. {reason}"));
        report.refusal = Some(error.trim_start_matches("4:").to_owned());
        report.add_fault(fault);
        report.exit = 4;
    } else {
        return false;
    }
    true
}
