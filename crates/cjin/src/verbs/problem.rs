use super::problem_report::problem_report;
use crate::call_elapsed::call_elapsed;
use crate::stop_said::stop_said;
use crate::tool_fault_log::{log_before_ending, meet_report, FAULTS_MET};
use cjin_report::Report;
use cjin_runner::RunFault;

pub(crate) fn problem(report: Report, error: &RunFault, json: bool, allow_finding: bool, ending: &dyn Fn(&mut Report)) -> i32 {
    let started = *crate::STARTED.get_or_init(std::time::Instant::now);
    meet_report(&FAULTS_MET, &report, call_elapsed(), started);
    let ended = usize::try_from(cjin_runner::runs_ended()).unwrap_or(usize::MAX);
    match problem_report(
        report, error, json, allow_finding, ended, &stop_said, &cjin_runner::take_held_open_line,
        &crate::tool_fault_log::said_and_logged, ending,
    ) {
        Err(message) => {
            eprintln!("{message}");
            4
        }
        Ok(mut report) => {
            meet_report(&FAULTS_MET, &report, call_elapsed(), started);
            log_before_ending(&mut report.findings);
            crate::answer::answer(
                &format!("{}\n", if json { report.json() } else { report.text() }),
                report.exit,
            )
        }
    }
}
