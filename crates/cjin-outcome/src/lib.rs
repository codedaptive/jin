mod cargo_fallback;
mod finished;
mod own_transcript;
mod quote_len;
pub use finished::cargo_finished;

pub fn pytest_outcome(code: Option<i32>, output: &str) -> (String, String) {
    let summary =
        output.lines().rev().find(|l| l.contains(" in ") && l.chars().next().is_some_and(|c| c.is_ascii_digit() || c == '='));
    let count = |word: &str| summary.map_or(0, |line| count_before(line, word));
    let (passed, failed, skipped) = (count("passed"), count("failed"), count("skipped"));
    let other = count("error") + count("errors") + count("xfailed") + count("xpassed");
    verdict(code, passed, failed, skipped, other, summary.unwrap_or("no summary"))
}

pub fn cargo_outcome(code: Option<i32>, output: &str, name: &str) -> (String, String) {
    let Some(exit) = code else { return ("error".into(), "the test did not finish".into()) };
    let own = own_transcript::own_transcript(output);
    let mut named = own.lines().filter(|l| l.starts_with("test ") && l.contains(" ... "));
    if named.next().is_some_and(|l| l.starts_with(&format!("test {name} ... "))) && named.next().is_none() {
        let summary = own.lines().rev().find(|l| l.trim_start().starts_with("test result:")).unwrap_or_default();
        let count = |word: &str| count_before(summary, word);
        let result = verdict(code, count("passed"), count("failed"), count("ignored"), 0, summary);
        if result.0 != "error" {
            return result;
        }
    }
    cargo_fallback::cargo_fallback(exit, name, &own)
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

/// The number written just before `word` in `line` (`3 passed` gives 3 for `passed`), 0 when none.
fn count_before(line: &str, word: &str) -> u32 {
    let tokens: Vec<&str> =
        line.split(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == '=').filter(|t| !t.is_empty()).collect();
    tokens.windows(2).filter(|w| w[1] == word).filter_map(|w| w[0].parse::<u32>().ok()).sum()
}

pub fn cargo_file(code: Option<i32>, output: &str, names: &[&str]) -> Option<Vec<(String, String)>> {
    let output = own_transcript::own_transcript(output);
    let mut verdicts = std::collections::BTreeMap::new();
    let mut failures = std::collections::BTreeMap::new();
    let mut active = None;
    let mut summary = None;
    for line in output.lines() {
        if let Some(result) = line.strip_prefix("test result: ") {
            if summary.replace(result).is_some() { return None; }
            active = None;
        } else if let Some((name, status)) = line.strip_prefix("test ").and_then(|s| s.rsplit_once(" ... ")) {
            let outcome = match status {
                "ok" => "pass",
                "FAILED" => "fail",
                s if s == "ignored" || s.starts_with("ignored, ") => "skipped",
                _ => return None,
            };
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
    let skipped = verdicts.values().filter(|&&v| v == "skipped").count();
    let summary = summary?;
    if verdicts.len() != names.len() || code != Some(if failed == 0 { 0 } else { 101 })
        || count_before(summary, "passed") as usize != names.len() - failed - skipped
        || count_before(summary, "failed") as usize != failed || count_before(summary, "ignored") as usize != skipped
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

pub fn cargo_failures(output: &str, names: &[&str]) -> Vec<Option<(String, String)>> {
    let output = own_transcript::own_transcript(output);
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
