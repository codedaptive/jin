use crate::TestOutcome;

pub(crate) fn libtest_line(line: &str, pending: &mut Option<String>) -> Option<(String, TestOutcome)> {
    let line = line.trim();
    let Some((mut name, mut status)) = test_line(line) else {
        let outcome = bare_status_outcome(line)?;
        return pending.take().map(|name| (name, outcome));
    };
    let mut outer = None;
    while let Some(inner) = test_line(status) {
        outer = Some(name);
        (name, status) = inner;
    }
    let outcome = status_prefix_outcome(status);
    if outcome.is_none() && !status.starts_with("bench:") {
        outer = Some(name);
    }
    *pending = outer.map(str::to_string);
    outcome.map(|outcome| (name.to_string(), outcome))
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
