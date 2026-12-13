//! Reading a runner's report of one test.

/// pytest's verdict on one node id: `pass` only when exactly one test passed and nothing failed, errored or
/// was skipped; `fail` when exactly one failed; otherwise `error` with why.
pub fn pytest_outcome(code: Option<i32>, output: &str) -> (String, String) {
    let summary =
        output.lines().rev().find(|l| l.contains(" in ") && l.chars().next().is_some_and(|c| c.is_ascii_digit() || c == '='));
    let count = |word: &str| summary.map_or(0, |line| count_before(line, word));
    let (passed, failed) = (count("passed"), count("failed"));
    let other = count("skipped") + count("error") + count("errors") + count("xfailed") + count("xpassed");
    verdict(code, passed, failed, other, summary.unwrap_or("no summary"))
}

/// libtest's verdict on one test `name`, from its `test result:` line; an error unless the run reports exactly that
/// test by name.
pub fn cargo_outcome(code: Option<i32>, output: &str, name: &str) -> (String, String) {
    let named = output.lines().filter(|l| l.starts_with("test ") && l.contains(" ... ")).collect::<Vec<_>>();
    if named.len() != 1 || !named[0].starts_with(&format!("test {name} ... ")) {
        return ("error".into(), format!("the runner did not run exactly {name}"));
    }
    let summary = output.lines().rev().find(|l| l.trim_start().starts_with("test result:"));
    let count = |word: &str| summary.map_or(0, |line| count_before(line, word));
    let (passed, failed) = (count("passed"), count("failed"));
    verdict(code, passed, failed, count("ignored"), summary.unwrap_or("no test result line"))
}

fn verdict(code: Option<i32>, passed: u32, failed: u32, other: u32, summary: &str) -> (String, String) {
    match (code, passed, failed, other) {
        (Some(0), 1, 0, 0) => ("pass".into(), String::new()),
        (Some(c), 0, 1, 0) if c != 0 => ("fail".into(), String::new()),
        (None, ..) => ("error".into(), "the test did not finish".into()),
        _ => ("error".into(), format!("the runner did not run exactly one test: {}", summary.trim())),
    }
}

/// The number written just before `word` in `line` (`3 passed` gives 3 for `passed`), 0 when none.
fn count_before(line: &str, word: &str) -> u32 {
    let tokens: Vec<&str> =
        line.split(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == '=').filter(|t| !t.is_empty()).collect();
    tokens.windows(2).filter(|w| w[1] == word).filter_map(|w| w[0].parse::<u32>().ok()).sum()
}
