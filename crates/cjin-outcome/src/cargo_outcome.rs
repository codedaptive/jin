use crate::cargo_status::cargo_status;
use crate::summary_counts::summary_counts;
use crate::test_line::test_line;

pub fn cargo_outcome(code: Option<i32>, output: &str, name: &str) -> (String, String) {
    let own = crate::join_glued::join_glued(crate::own_transcript::own_transcript(output), code);
    let prefix = format!("test {name} ... ");
    let mut results = own.lines().filter_map(|line| line.strip_prefix(&prefix));
    let (Some(status), None) = (results.next(), results.next()) else {
        return ("error".into(), format!("the run did not report exactly one result for {name}"));
    };
    let Some(c) = code else {
        return ("error".into(), "the test did not finish".into());
    };
    let mut summaries = own.lines().filter_map(|line| line.strip_prefix("test result: "));
    if let (Some(summary), None) = (summaries.next(), summaries.next()) {
        if let Some(outcome) = judge(c, status, summary, &own) {
            return (outcome.into(), String::new());
        }
    }
    ("error".into(), format!("status {status:?} with exit code {c}"))
}

fn judge(code: i32, status: &str, summary: &str, own: &str) -> Option<&'static str> {
    let lines: Vec<_> = own.lines().collect();
    let (outcome, passed, failed) = match cargo_status(status) {
        Some("skipped") => ("skipped", 0, 0),
        Some("pass") => ("pass", 1, 0),
        Some("fail") => ("fail", 0, 1),
        Some(_) => return None,
        None if lines.iter().filter(|line| test_line(line)).count() != 1 => return None,
        None if code == 0 => ("pass", 1, 0),
        None => ("fail", 0, 1),
    };
    summary_counts(Some(code), summary, &lines, passed, failed).then_some(outcome)
}
