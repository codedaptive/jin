use cjin_cases::{STORE_NOT_READY_NOTHING_RUN, STORE_NOT_READY_NOT_KEPT};
use cjin_report::ENDING_STARTS;

pub(super) fn close_finding(findings: &mut Vec<String>, lines: Vec<String>) {
    let at = findings
        .iter()
        .position(|finding| {
            [STORE_NOT_READY_NOT_KEPT, STORE_NOT_READY_NOTHING_RUN]
                .iter()
                .chain(&ENDING_STARTS)
                .any(|start| finding.starts_with(start))
        })
        .unwrap_or(findings.len());
    let not_closed = |line: &String| line.starts_with("call not closed:");
    let said = findings.iter().any(not_closed);
    findings.splice(at..at, lines.into_iter().filter(|line| !(said && not_closed(line))));
}

#[cfg(test)]
#[path = "close_finding_tests.rs"]
mod tests;
