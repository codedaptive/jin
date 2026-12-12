use super::filter_name::filter_name;
use super::testing_name::testing_name;
use crate::text::RunLog;
use crate::TestTime;

pub(crate) fn read_times(log: &RunLog<'_>) -> Vec<TestTime> {
    log.plain_lines()
        .filter_map(|line| {
            let (name, seconds) = xctest_time(&line).or_else(|| testing_time(&line))?;
            Some(TestTime { name, seconds })
        })
        .collect()
}

fn xctest_time(line: &str) -> Option<(String, f64)> {
    let (test, rest) = line.trim().strip_prefix("Test Case '")?.split_once("' ")?;
    let mut words = rest.split_whitespace();
    if !matches!(words.next()?, "passed" | "failed") {
        return None;
    }
    let seconds = words.next()?.strip_prefix('(')?.parse().ok()?;
    Some((filter_name(test), seconds))
}

fn testing_time(line: &str) -> Option<(String, f64)> {
    let (name, rest) = testing_name(line)?;
    let before = &line[..line.len() - rest.len()];
    if before.ends_with(" test case ") || before.ends_with(" test cases ") {
        return None;
    }
    let mut words = rest.split_whitespace();
    if !matches!(words.next()?, "passed" | "failed") || words.next()? != "after" {
        return None;
    }
    Some((name, words.next()?.parse().ok()?))
}
