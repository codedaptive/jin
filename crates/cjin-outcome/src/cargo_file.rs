use crate::cargo_status::cargo_status;
use crate::summary_counts::summary_counts;

pub fn cargo_file(code: Option<i32>, output: &str, names: &[&str]) -> Option<Vec<(String, String)>> {
    let output = crate::join_glued::join_glued(crate::own_transcript::own_transcript(output), code);
    let mut verdicts = std::collections::BTreeMap::new();
    let mut failures = std::collections::BTreeMap::new();
    let mut active = None;
    let mut summary = None;
    let lines: Vec<_> = output.lines().collect();
    let visible = crate::mask_quoted_failure::mask_quoted_failure(&lines);
    if visible.iter().enumerate().any(|(at, line)| {
        crate::test_line::test_line(line) && crate::region_statuses::region_statuses(&visible, at).next().is_some()
    }) {
        return None;
    }
    for &line in &lines {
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
    if verdicts.len() != names.len() || !summary_counts(code, summary?, &lines, passed, failed)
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

#[cfg(test)]
#[path = "cargo_file_tests.rs"]
mod tests;
