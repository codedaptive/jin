//! Batch diagnostics and final status.
use super::Report;
use std::collections::BTreeMap;
/// A local problem requires attention even when more work would normally request another batch.
pub fn exit_code(report: &Report, tracer_fault: bool) -> i32 {
    if tracer_fault {
        4
    } else if report.refusal.is_some() {
        3
    } else if report.remaining > 0 {
        5
    } else if report.ran.iter().any(|r| r.outcome != "pass") || report.answered.iter().any(|(_, a)| a.outcome != "pass") {
        1
    } else {
        0
    }
}

/// Counts all selection reasons, including newly discovered tests.
pub fn file_counts(to_run: &[(cjin_cases::TestCase, Vec<String>)]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for (_, why) in to_run {
        for file in why {
            *counts.entry(file.clone()).or_default() += 1;
        }
    }
    counts
}

/// The ten most frequent reasons for the human-readable batch notice.
pub fn changed_files(counts: &BTreeMap<String, usize>) -> String {
    let mut list: Vec<_> = counts.iter().collect();
    list.sort_by(|a, b| b.1.cmp(a.1));
    list.iter()
        .take(10)
        .map(|(f, n)| format!("{f} ({n})"))
        .collect::<Vec<_>>()
        .join(", ")
}
