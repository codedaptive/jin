use crate::cargo_status::cargo_status;
use crate::count_before::count_before;

pub fn cargo_file(code: Option<i32>, output: &str, names: &[&str]) -> Option<Vec<(String, String)>> {
    let output = crate::own_transcript::own_transcript(output);
    let mut verdicts = std::collections::BTreeMap::new();
    let mut failures = std::collections::BTreeMap::new();
    let mut active = None;
    let mut summary = None;
    for line in output.lines() {
        if let Some(result) = line.strip_prefix("test result: ") {
            if summary.replace(result).is_some() { return None; }
            active = None;
        } else if let Some((name, status)) = line.strip_prefix("test ").and_then(|s| s.split_once(" ... ")) {
            if verdicts.insert(name, cargo_status(status)?).is_some() { return None; }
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
    verdicts.retain(|name, outcome| *outcome != "skipped" || names.contains(name));
    let passed = verdicts.values().filter(|&&v| v == "pass").count();
    let failed = verdicts.values().filter(|&&v| v == "fail").count();
    if verdicts.len() != names.len() || !cargo_summary_matches(code, summary?, passed, failed)
        || failures.keys().any(|name| verdicts.get(name) != Some(&"fail")) {
        return None;
    }
    names.iter().map(|&name| {
        let outcome = verdicts.remove(name)?;
        let text = failures.remove(name).unwrap_or_else(|| {
            let status = if outcome == "skipped" { "ignored" } else { outcome };
            format!("test {name} ... {status}")
        });
        Some((outcome.to_owned(), text))
    }).collect()
}

fn cargo_summary_matches(code: Option<i32>, summary: &str, passed: usize, failed: usize) -> bool {
    code == Some(if failed == 0 { 0 } else { 101 })
        && count_before(summary, "passed") as usize == passed
        && count_before(summary, "failed") as usize == failed
        && summary.starts_with(if failed == 0 { "ok." } else { "FAILED." })
}
