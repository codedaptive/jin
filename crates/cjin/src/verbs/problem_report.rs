use super::finding_line::finding_line;
use super::first_fault_last::first_fault_last;
use crate::error_exit::error_exit;
use crate::fault_ending::fault_ending;
use cjin_report::Report;
use std::sync::atomic::Ordering;

pub(crate) fn problem_report(
    mut report: Report,
    error: &str,
    json: bool,
    allow_finding: bool,
    stop: &dyn Fn(usize, bool) -> Option<String>,
    held: &dyn Fn() -> Option<String>,
) -> Result<Report, String> {
    let (exit, message, ended) = error_exit(error, allow_finding);
    let (exit, message, earlier) = match (exit, report.refusal.take()) {
        (5, Some(fault)) => (4, error_exit(&fault, false).1, Some(message)),
        (exit, earlier) => (exit, message, earlier),
    };
    report.exit = if cjin_report::finish::exit_code(&report) == 1 { 1 } else { exit };
    let kept = crate::saved::saved(error, crate::SAVE_LOST.load(Ordering::SeqCst));
    if exit == 4 {
        let stop = stop(usize::from(ended), kept);
        if report.exit == 4 && !json {
            let mut lines: Vec<_> = report.findings.iter().map(|finding| finding_line(finding)).collect();
            let text = first_fault_last(earlier, stop, message);
            let text = match (report.default_base.as_deref(), text.rsplit_once('\n')) {
                (Some(line), Some((head, last))) => format!("{head}\n{line}\n{last}"),
                (Some(line), None) => format!("{line}\n{text}"),
                (None, _) => text,
            };
            lines.push(fault_ending(held(), &text));
            return Err(lines.join("\n"));
        }
        report.refusal = Some([earlier, stop, Some(message)].into_iter().flatten().collect::<Vec<_>>().join("\n"));
    } else {
        report.refusal = earlier;
        report.findings.push(message);
        if exit == 5 {
            if let Some(line) = stop(usize::from(ended), kept) {
                report.findings.push(crate::repeat_said::repeat_said(&line));
            }
        }
    }
    crate::named_fault::named_fault(&mut report);
    Ok(report)
}
