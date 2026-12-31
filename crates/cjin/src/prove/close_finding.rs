use cjin_cases::{STORE_NOT_READY_NOTHING_RUN, STORE_NOT_READY_NOT_KEPT};
use cjin_report::{Report, ENDING_STARTS};

pub(super) fn close_finding(report: &mut Report, mut lines: Vec<String>) {
    let findings = &mut report.findings;
    let at = findings
        .iter()
        .position(|finding| {
            [STORE_NOT_READY_NOT_KEPT, STORE_NOT_READY_NOTHING_RUN]
                .iter()
                .chain(&ENDING_STARTS)
                .any(|start| finding.starts_with(start))
        })
        .unwrap_or(findings.len());
    let at = report.held_endings.iter().fold(at, |first, (slot, _)| first.min(*slot));
    let not_closed = |line: &String| line.starts_with("call not closed:");
    if findings.iter().any(not_closed) {
        lines.retain(|line| !not_closed(line));
    }
    for (slot, _) in &mut report.held_endings {
        *slot += lines.len();
    }
    findings.splice(at..at, lines);
}

#[cfg(test)]
#[path = "close_finding_tests.rs"]
mod tests;
