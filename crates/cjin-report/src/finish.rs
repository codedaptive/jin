//! Batch diagnostics and final status.
use super::Report;
/// Work left wins over a failure unless a refusal prevents progress.
pub fn exit_code(report: &Report, refusals: &[String]) -> i32 {
    // Work left comes first, so a failure in an early batch does not stop the batches; the last batch reports it.
    let bad = report.ran.iter().any(|r| r.outcome != "pass") || report.answered.iter().any(|(_, a)| a.outcome != "pass");
    if report.remaining > 0 && refusals.is_empty() {
        5
    } else if bad {
        1
    } else if !refusals.is_empty() {
        3
    } else {
        0
    }
}

/// Each changed file and how many planned tests read it, most first.
pub fn changed_files(to_run: &[(cjin_cases::TestCase, Vec<String>)]) -> String {
    let mut counts: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for (_, why) in to_run {
        for file in why {
            *counts.entry(file).or_default() += 1;
        }
    }
    let mut list: Vec<_> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1));
    list.iter().take(10).map(|(f, n)| format!("{f} ({n})")).collect::<Vec<_>>().join(", ")
}
