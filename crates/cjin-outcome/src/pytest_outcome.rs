use crate::count_before::count_before;

pub fn pytest_outcome(code: Option<i32>, output: &str) -> (String, String) {
    let summary =
        output.lines().rev().find(|l| l.contains(" in ") && l.chars().next().is_some_and(|c| c.is_ascii_digit() || c == '='));
    let count = |word: &str| summary.map_or(0, |line| count_before(line, word));
    let passed = count("passed") + match (count("xfailed"), count("xpassed")) {
        (1, 0) | (0, 1) | (2, 0) | (1, 1) => 1,
        (xfailed, xpassed) => xfailed + xpassed,
    };
    let other = count("error") + count("errors");
    verdict(code, passed, count("failed"), count("skipped"), other, summary.unwrap_or("no summary"))
}

fn verdict(code: Option<i32>, passed: u32, failed: u32, skipped: u32, other: u32, summary: &str) -> (String, String) {
    match (code, passed, failed, skipped, other) {
        (Some(0), 1, 0, 0, 0) => ("pass".into(), String::new()),
        (Some(c), 0, 1, 0, 0) if c != 0 => ("fail".into(), String::new()),
        (Some(0), 0, 0, 1, 0) => ("skipped".into(), String::new()),
        (None, ..) => ("error".into(), "the test did not finish".into()),
        _ => ("error".into(), format!("the runner did not run exactly one test: {}", summary.trim())),
    }
}
