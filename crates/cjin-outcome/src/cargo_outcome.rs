use crate::cargo_status::cargo_status;
use crate::entry_status::entry_status;
use crate::stop::stop;
use crate::summary_counts::summary_counts;
use crate::test_line::test_line;

pub fn cargo_outcome(code: Option<i32>, output: &str, name: &str) -> (String, String) {
    let own = crate::join_glued::join_glued(crate::own_transcript::own_transcript(output), code);
    let prefix = format!("test {name} ... ");
    let mut results = own.lines().enumerate().filter_map(|(at, line)| {
        line.strip_prefix(&prefix).map(|status| (at, status))
    });
    let (Some((at, status)), None) = (results.next(), results.next()) else {
        return ("error".into(), format!("the run did not report exactly one result for {name}"));
    };
    let Some(c) = code else {
        return ("error".into(), "the test did not finish".into());
    };
    let mut summaries = own.lines().filter_map(|line| line.strip_prefix("test result: "));
    if let (Some(summary), None) = (summaries.next(), summaries.next()) {
        if let Some(outcome) = judge(c, at, status, summary, &own) {
            return (outcome.into(), String::new());
        }
    }
    ("error".into(), format!("status {status:?} with exit code {c}"))
}

fn judge(code: i32, at: usize, status: &str, summary: &str, own: &str) -> Option<&'static str> {
    let lines: Vec<_> = own.lines().collect();
    let reported = cargo_status(status).filter(|_| {
        !lines[at + 1..].iter()
            .take_while(|line| !stop(line) && !line.starts_with("test result: "))
            .any(|line| matches!(entry_status(line), Some("pass" | "fail")))
    });
    let (outcome, passed, failed) = match reported {
        Some("skipped") => ("skipped", 0, 0),
        Some("pass") => ("pass", 1, 0),
        Some("fail") => ("fail", 0, 1),
        Some(_) => return None,
        None if lines.iter().filter(|line| test_line(line)).count() != 1 => return None,
        None if crate::region_statuses::region_statuses(&lines, at).next().is_none() => return None,
        None if code == 0 => ("pass", 1, 0),
        None => ("fail", 0, 1),
    };
    summary_counts(Some(code), summary, &lines, passed, failed).then_some(outcome)
}

#[cfg(test)]
#[path = "cargo_outcome_tests.rs"]
mod tests;
