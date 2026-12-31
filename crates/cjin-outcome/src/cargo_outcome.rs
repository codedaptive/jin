use crate::cargo_status::cargo_status;
use crate::cargo_summary_matches::cargo_summary_matches;

pub fn cargo_outcome(code: Option<i32>, output: &str, name: &str) -> (String, String) {
    let own = crate::own_transcript::own_transcript(output);
    let prefix = format!("test {name} ... ");
    let lines: Vec<&str> = own.lines().collect();
    let mut results = lines.iter().enumerate().filter_map(|(at, line)| Some((at, line.strip_prefix(&prefix)?)));
    let (Some((at, status)), None) = (results.next(), results.next()) else {
        return ("error".into(), format!("the run did not report exactly one result for {name}"));
    };
    let after = &lines[at + 1..];
    let summary = after.iter().find_map(|line| line.strip_prefix("test result: "));
    let read = match cargo_status(status, after.iter().copied()) {
        Some((outcome, true)) => summary
            .filter(|s| cargo_summary_matches(code, s, (outcome == "pass").into(), (outcome == "fail").into()))
            .map(|_| outcome),
        read => read.map(|(outcome, _)| outcome),
    };
    match (code, read) {
        (Some(0), Some(outcome @ ("pass" | "skipped"))) => (outcome.into(), String::new()),
        (Some(c), Some("fail")) if c != 0 => ("fail".into(), String::new()),
        (None, _) => ("error".into(), "the test did not finish".into()),
        (Some(c), _) => ("error".into(), format!("status {status:?} with exit code {c}")),
    }
}

#[cfg(test)]
#[path = "cargo_outcome_tests.rs"]
mod tests;
