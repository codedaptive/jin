use crate::error_exit::error_exit;
use crate::stop_said::stop_said;
use cjin_report::Report;
use std::sync::atomic::Ordering;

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
    let kept = crate::saved::saved(error, crate::SAVE_LOST.load(Ordering::SeqCst));
    if exit == 4 {
        let mut lines = earlier.into_iter().collect::<Vec<_>>();
        lines.extend(stop_said(usize::from(ended), kept));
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
            if let Some(line) = stop_said(usize::from(ended), kept) {
                report.findings.push(format!("{line} Repeat the same command."));
            }
        }
    }
    crate::named_fault::named_fault(&mut report);
    Ok(report)
}
