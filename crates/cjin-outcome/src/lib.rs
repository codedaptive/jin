//! Reading a runner's report of one test.
mod finished;
pub use finished::cargo_finished;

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

/// Validate the complete libtest summary and match named results in request order.
/// A partial or ambiguous transcript needs isolated retries.
pub fn cargo_file(code: Option<i32>, output: &str, names: &[&str]) -> Option<Vec<(String, String)>> {
    let mut verdicts = std::collections::BTreeMap::new();
    let mut failures = std::collections::BTreeMap::new();
    let mut active = None;
    let mut summary = None;
    for line in output.lines() {
        if let Some(result) = line.strip_prefix("test result: ") {
            if summary.replace(result).is_some() { return None; }
            active = None;
        } else if let Some((name, status)) = line.strip_prefix("test ").and_then(|s| s.rsplit_once(" ... ")) {
            let outcome = match status { "ok" => "pass", "FAILED" => "fail", _ => return None };
            if verdicts.insert(name, outcome).is_some() { return None; }
        } else if let Some(name) = line.strip_prefix("---- ").and_then(|l| l.strip_suffix(" stdout ----")) {
            if failures.insert(name, String::new()).is_some() { return None; }
            active = Some(name);
        } else if line == "failures:" {
            active = None;
        } else if let Some(name) = active {
            let text = failures.get_mut(name)?;
            text.push_str(line);
            text.push('\n');
        }
    }
    let failed = verdicts.values().filter(|&&v| v == "fail").count();
    let summary = summary?;
    if verdicts.len() != names.len() || code != Some(if failed == 0 { 0 } else { 101 })
        || count_before(summary, "passed") as usize != names.len() - failed
        || count_before(summary, "failed") as usize != failed || count_before(summary, "ignored") != 0
        || !summary.starts_with(if failed == 0 { "ok." } else { "FAILED." })
        || failures.keys().any(|name| verdicts.get(name) != Some(&"fail")) {
        return None;
    }
    names.iter().map(|&name| {
        let outcome = verdicts.remove(name)?;
        let text = failures.remove(name).unwrap_or_else(|| format!("test {name} ... {outcome}"));
        Some((outcome.to_owned(), text))
    }).collect()
}

/// For each of `names`, its failure when libtest's `output` reports one explicitly (`test <name> ... FAILED`, once,
/// with its `---- <name> stdout ----` text when present), else None: what a run that did not finish, or whose report
/// is incomplete, still says for certain (ruling 73).
pub fn cargo_failures(output: &str, names: &[&str]) -> Vec<Option<(String, String)>> {
    let mut failed: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    let mut texts: std::collections::BTreeMap<&str, String> = std::collections::BTreeMap::new();
    let mut active = None;
    for line in output.lines() {
        if let Some(name) = line.strip_prefix("test ").and_then(|s| s.strip_suffix(" ... FAILED")) {
            *failed.entry(name).or_insert(0) += 1;
        } else if let Some(name) = line.strip_prefix("---- ").and_then(|l| l.strip_suffix(" stdout ----")) {
            active = Some(name);
            texts.entry(name).or_default();
        } else if line == "failures:" || line.starts_with("test result: ") {
            active = None;
        } else if let Some(name) = active {
            let text = texts.entry(name).or_default();
            text.push_str(line);
            text.push('\n');
        }
    }
    names.iter().map(|&name| (failed.get(name) == Some(&1)).then(|| {
        ("fail".to_string(), texts.remove(name).unwrap_or_else(|| format!("test {name} ... FAILED")))
    })).collect()
}
