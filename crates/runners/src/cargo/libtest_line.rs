use crate::TestOutcome;

pub(crate) fn libtest_line(
    line: &str,
    at: usize,
    waiting: &mut Vec<(String, (usize, usize))>,
) -> Option<(String, TestOutcome, (usize, usize))> {
    let line = line.trim();
    let Some((mut name, mut status)) = test_line(line) else {
        let outcome = bare_status_outcome(line)?;
        if waiting.len() != 1 {
            return None;
        }
        return waiting.pop().map(|(name, seen)| (name, outcome, seen));
    };
    let mut depth = 0;
    while let Some(inner) = test_line(status) {
        waiting.push((name.to_owned(), (at, depth)));
        depth += 1;
        (name, status) = inner;
    }
    if let Some(outcome) = status_prefix_outcome(status) {
        return Some((name.to_owned(), outcome, (at, depth)));
    }
    if !status.starts_with("bench:") {
        waiting.push((name.to_owned(), (at, depth)));
    }
    None
}

fn test_line(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix("test ")?;
    let (name, status) = rest.split_once(" ... ").or_else(|| rest.strip_suffix(" ...").map(|name| (name, "")))?;
    Some((name.trim(), status.trim()))
}

fn status_prefix_outcome(status: &str) -> Option<TestOutcome> {
    if status.starts_with("ok") {
        Some(TestOutcome::Passed)
    } else if status.starts_with("FAILED") {
        Some(TestOutcome::Failed)
    } else {
        status.starts_with("ignored").then_some(TestOutcome::Skipped)
    }
}

fn bare_status_outcome(line: &str) -> Option<TestOutcome> {
    match line {
        "ok" => Some(TestOutcome::Passed),
        "FAILED" => Some(TestOutcome::Failed),
        line if line == "ignored" || line.starts_with("ignored, ") => Some(TestOutcome::Skipped),
        _ => None,
    }
}
