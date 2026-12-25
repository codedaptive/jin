use crate::stop_line::STOP_LINE_START;
use cjin_cases::{STORE_NOT_READY_NOTHING_RUN, STORE_NOT_READY_NOT_KEPT};

pub(super) fn close_finding(findings: &mut Vec<String>, unclosed: Option<String>) {
    let Some(line) = unclosed else { return };
    let at = findings
        .iter()
        .position(|finding| {
            [STORE_NOT_READY_NOT_KEPT, STORE_NOT_READY_NOTHING_RUN, STOP_LINE_START]
                .iter()
                .any(|start| finding.starts_with(start))
        })
        .unwrap_or(findings.len());
    findings.insert(at, line);
}

#[cfg(test)]
#[path = "close_finding_tests.rs"]
mod tests;
