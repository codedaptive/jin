use crate::error_exit::error_exit;
use cjin_cases::ToolFault;
use cjin_report::Report;

pub(crate) fn problem_report(
    mut report: Report,
    error: &str,
    json: bool,
    allow_finding: bool,
    stop_said: fn(usize, bool) -> Option<String>,
) -> Result<Report, String> {
    let (exit, message, ended) = error_exit(error, allow_finding);
    let kept = !crate::save_failed::save_failed(error)
        && !report.refusal.as_deref().is_some_and(crate::save_failed::save_failed);
    let (exit, first, later) = match (exit, report.refusal.take()) {
        (5, Some(fault)) => (4, error_exit(&fault, false).1, Some(message)),
        (4, Some(earlier)) => (4, earlier, Some(message)),
        (exit, earlier) => (exit, message, earlier),
    };
    report.exit = if cjin_report::finish::exit_code(&report) == 1 { 1 } else { exit };
    if exit == 4 {
        let mut lines = later.into_iter().collect::<Vec<_>>();
        let held = report.findings.iter().position(|line| line.starts_with("cjin was told to stop:")).map(|at| report.findings.remove(at));
        lines.extend(held.or_else(|| stop_said(usize::from(ended), kept)));
        lines.push(first);
        report.refusal = Some(lines.join("\n"));
        crate::named_fault::named_fault(&mut report);
        if report.exit == 4 {
            let message = ends_on_first(&report);
            if !json {
                return Err(message);
            }
            report.refusal = Some(message);
        }
    } else {
        report.refusal = later;
        report.findings.push(first);
        if exit == 5 {
            if let Some(line) = stop_said(usize::from(ended), kept) {
                report.findings.push(format!("{line} Repeat the same command."));
            }
        }
    }
    crate::named_fault::named_fault(&mut report);
    Ok(report)
}

fn ends_on_first(report: &Report) -> String {
    let held = |line: &&str| ToolFault::from_text(line).is_some_and(|fault| report.faults.contains(&fault));
    let ending = report.faults.iter().skip(1).chain(report.faults.first()).map(ToolFault::line);
    report.refusal.iter().flat_map(|refusal| refusal.lines()).filter(|line| !held(line)).map(str::to_owned)
        .chain(ending).collect::<Vec<_>>().join("\n")
}
