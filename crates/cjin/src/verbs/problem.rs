use crate::error_exit::error_exit;
use crate::stop_said::stop_said;
use cjin_report::Report;

pub(crate) fn problem(mut report: Report, error: &str, json: bool, allow_finding: bool) -> i32 {
    let (exit, message, ended) = error_exit(error, allow_finding);
    let earlier = report.refusal.take();
    report.exit = if cjin_report::finish::exit_code(&report, false) == 1 { 1 } else { exit };
    if exit == 4 {
        let mut lines = earlier.into_iter().collect::<Vec<_>>();
        lines.extend(stop_said(0));
        lines.push(message);
        let message = lines.join("\n");
        if report.exit == 4 && !json {
            eprintln!("cjin: {message}");
            return 4;
        }
        report.refusal = Some(message);
    } else {
        report.refusal = earlier;
        report.findings.push(message);
        if exit == 5 {
            if let Some(line) = stop_said(usize::from(ended)) {
                report.findings.push(format!("{line} Repeat the same command."));
            }
        }
    }
    println!("{}", if json { report.json() } else { report.text() });
    report.exit
}
