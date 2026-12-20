use crate::error_exit::error_exit;
use crate::stop_said::stop_said;
use cjin_report::Report;

pub(crate) fn problem_report(
    mut report: Report,
    error: &str,
    json: bool,
    allow_finding: bool,
) -> Result<Report, String> {
    let (exit, message, ended) = error_exit(error, allow_finding);
    let (exit, message, earlier) = match (exit, report.refusal.take()) {
        (5, Some(fault)) => (4, error_exit(&fault, false).1, Some(message)),
        (exit, earlier) => (exit, message, earlier),
    };
    report.exit = if cjin_report::finish::exit_code(&report) == 1 { 1 } else { exit };
    if exit == 4 {
        let mut lines = earlier.into_iter().collect::<Vec<_>>();
        lines.extend(stop_said(usize::from(ended)));
        lines.push(message);
        let message = lines.join("\n");
        if report.exit == 4 && !json {
            return Err(message);
        }
        report.refusal = Some(message);
    } else {
        report.refusal = earlier;
        report.findings.push(message);
        if exit == 5 {
            report.findings.push(match stop_said(usize::from(ended)) {
                Some(line) => format!("{line} Repeat the same command."),
                None => "Repeat the same command.".into(),
            });
        }
    }
    crate::named_fault::named_fault(&mut report);
    Ok(report)
}
