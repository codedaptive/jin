use crate::Proved;
use cjin_report::Report;

pub(crate) fn stop_ending(reason: &str, report: &mut Report, launched: usize) -> Option<Result<Proved, String>> {
    if reason.contains("because Jin was told to stop") {
        report.not_run.clear();
        report.total_unknown = true;
        if report.exit != 1 {
            report.exit = cjin_report::finish::exit_code(report);
        }
        report.not_run.push(format!("Jin was told to stop; 1 run ended. Run the same command again to do the work. {reason}"));
        return Some(Ok(Proved { launched, stopped: 1, ..Proved::default() }));
    }
    reason.contains("was stopped at the bound").then(|| {
        let when = if launched == 0 { " before the first test could be launched" } else { "" };
        Err(format!("4:the bound passed{when}; {launched} test runs started. {reason}"))
    })
}
