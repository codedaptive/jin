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
    let summary = after.iter().rev().find_map(|line| line.strip_prefix("test result: "));
    let read = cargo_status(status, after.iter().copied());
    match (code, read, summary) {
        (None, _, _) => ("error".into(), "the test did not finish".into()),
        (_, Some((outcome @ ("pass" | "fail"), _)), Some(summary)) => {
            let (passed, failed) = entry_counts(&lines);
            match cargo_summary_matches(code, summary, passed, failed) {
                Ok(()) => (outcome.into(), String::new()),
                Err(why) => ("error".into(), why),
            }
        }
        (Some(0), Some((outcome @ ("pass" | "skipped"), false)), _) => (outcome.into(), String::new()),
        (Some(c), Some(("fail", false)), _) if c != 0 => ("fail".into(), String::new()),
        (Some(c), _, _) => ("error".into(), format!("status {status:?} with exit code {c}")),
    }
}

fn entry_counts(lines: &[&str]) -> (usize, usize) {
    let mut passed = 0;
    let mut failed = 0;
    for (at, line) in lines.iter().enumerate() {
        let Some((_, status)) = line.strip_prefix("test ").and_then(|s| s.split_once(" ... ")) else { continue };
        match cargo_status(status, lines[at + 1..].iter().copied()) {
            Some(("pass", _)) => passed += 1,
            Some(("fail", _)) => failed += 1,
            _ => {}
        }
    }
    (passed, failed)
}

#[cfg(test)]
#[path = "cargo_outcome_tests.rs"]
mod tests;
