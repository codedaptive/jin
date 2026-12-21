use super::problem_report::problem_report;
use cjin_report::Report;

pub(crate) fn problem(report: Report, error: &str, json: bool, allow_finding: bool) -> i32 {
    if crate::save_failed::save_failed(error) {
        crate::SAVE_FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    match problem_report(report, error, json, allow_finding, crate::stop_said::stop_said) {
        Err(message) => {
            eprintln!("cjin: {message}");
            4
        }
        Ok(report) => crate::answer::answer(
            &format!("{}\n", if json { report.json() } else { report.text() }),
            report.exit,
        ),
    }
}
