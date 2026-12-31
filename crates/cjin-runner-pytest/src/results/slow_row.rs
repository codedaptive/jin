use cjin_rows::Reason;
use cjin_runner::TestRun;

pub(super) fn slow_row(test: TestRun, node: &str, stop: Option<&str>) -> TestRun {
    if stop.and_then(|s| s.strip_prefix("slow\n")) != Some(node) {
        return test;
    }
    let why = test.output.lines().rev().find(|line| !line.trim().is_empty())
        .map(str::to_owned).unwrap_or_else(|| super::error_why(&test.output));
    TestRun { reason: Some(Reason::Limit), outcome: "error".into(), why, ..test }
}

#[cfg(test)]
#[path = "slow_row_tests.rs"]
mod tests;
