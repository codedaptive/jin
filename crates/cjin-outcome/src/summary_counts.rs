use crate::count_before::count_before;
use crate::running::running;
use crate::test_line::test_line;

pub(crate) fn summary_counts(code: Option<i32>, summary: &str, lines: &[&str], passed: usize, failed: usize) -> bool {
    let tests = lines.iter().filter(|line| test_line(line)).count();
    code == Some(if failed == 0 { 0 } else { 101 })
        && count_before(summary, "passed") as usize == passed
        && count_before(summary, "failed") as usize == failed
        && summary.starts_with(if failed == 0 { "ok." } else { "FAILED." })
        && tests == passed + failed + count_before(summary, "ignored") as usize
        && lines.iter().filter(|line| running(line)).all(|line| {
            line.split_whitespace().nth(1).and_then(|n| n.parse::<usize>().ok()) == Some(tests)
        })
}

#[cfg(test)]
#[path = "summary_counts_tests.rs"]
mod tests;
