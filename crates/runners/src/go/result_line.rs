use crate::TestOutcome;

pub(super) fn result_line(line: &str) -> Option<(&str, TestOutcome, &str)> {
    let rest = line.trim().strip_prefix("--- ")?;
    let (word, rest) = rest.split_once(": ")?;
    let outcome = match word {
        "PASS" => TestOutcome::Passed,
        "FAIL" => TestOutcome::Failed,
        "SKIP" => TestOutcome::Skipped,
        _ => return None,
    };
    let (name, secs) = rest.rsplit_once(" (")?;
    Some((name, outcome, secs.strip_suffix(')')?))
}
