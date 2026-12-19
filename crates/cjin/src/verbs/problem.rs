use crate::error_exit::error_exit;
use crate::told_to_stop::told_to_stop;
use cjin_report::Report;

pub(crate) fn problem(mut report: Report, error: &str, json: bool, allow_finding: bool) -> i32 {
    let stopped = cjin_runner::stop_requested();
    let (mut exit, message, ended) = error_exit(error, stopped, allow_finding);
    let finding = exit == 1;
    if stopped && cjin_report::finish::exit_code(&report, false) == 1 {
        exit = 1;
    }
    report.exit = exit;
    if finding || exit == 5 {
        report.findings.push(message);
        if exit == 5 {
            if let Some(line) = told_to_stop(&crate::STOP_SAID, usize::from(ended)) {
                report.findings.push(line);
            }
        }
        println!("{}", if json { report.json() } else { report.text() });
        return exit;
    }
    let message = match report.refusal.take() {
        Some(local) => format!("{local}\n{message}"),
        None => message,
    };
    if json {
        report.refusal = Some(message);
        println!("{}", report.json());
    } else {
        eprintln!("cjin: {message}");
    }
    exit
}
