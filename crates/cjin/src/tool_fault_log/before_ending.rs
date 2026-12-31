use cjin_report::{Report, ENDING_STARTS};

pub(crate) fn before_ending(report: &mut Report, line: String) {
    if report.findings.contains(&line) {
        return;
    }
    let ending = report.findings.iter().position(|element| {
        element.lines().any(|part| part.starts_with("cjin: ") || ENDING_STARTS.iter().any(|start| part.starts_with(start)))
    });
    let first = ending.unwrap_or(report.findings.len());
    let at = report.held_endings.iter().fold(first, |at, (slot, _)| at.min(*slot));
    for (slot, _) in &mut report.held_endings {
        *slot += 1;
    }
    report.findings.insert(at, line);
}
