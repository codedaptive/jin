use crate::cargo_status::cargo_status;

pub fn cargo_outcome(code: Option<i32>, output: &str, name: &str) -> (String, String) {
    let own = crate::join_glued::join_glued(crate::own_transcript::own_transcript(output), code);
    let prefix = format!("test {name} ... ");
    let mut results = own.lines().filter_map(|line| line.strip_prefix(&prefix));
    let (Some(status), None) = (results.next(), results.next()) else {
        return ("error".into(), format!("the run did not report exactly one result for {name}"));
    };
    match (code, cargo_status(status)) {
        (Some(0), Some(outcome @ ("pass" | "skipped"))) => (outcome.into(), String::new()),
        (Some(c), Some("fail")) if c != 0 => ("fail".into(), String::new()),
        (None, _) => ("error".into(), "the test did not finish".into()),
        (Some(c), _) => ("error".into(), format!("status {status:?} with exit code {c}")),
    }
}
