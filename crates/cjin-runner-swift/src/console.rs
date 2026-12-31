use crate::results::{End, Ended};
use std::collections::{BTreeMap, BTreeSet};

fn printed(line: &str) -> Option<(String, &str)> {
    let (mark, rest) = line.split_once("Test ")?;
    if mark.chars().any(|c| c.is_ascii_alphanumeric() || c.is_ascii_punctuation()) || rest.starts_with("run with ") || rest.starts_with("Case '") {
        return None;
    }
    let (name, said) = [" recorded an issue", " failed after ", " passed after ", " started.", " skipped"].iter()
        .filter_map(|word| rest.find(word)).min().map(|at| rest.split_at(at))?;
    let name = name.strip_prefix("case passing ").map_or(name, |case| case.rsplit_once(" to ").map_or(case, |(_, test)| test));
    let name = match name.rsplit_once(" with ") {
        Some((test, count)) if count.ends_with(" test cases") || count.ends_with(" test case") => test,
        _ => name,
    };
    Some((name.to_string(), said))
}

pub fn testing_failed(output: &str) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    let mut open: Option<String> = None;
    for line in output.lines() {
        let said = printed(line).filter(|(_, rest)| rest.starts_with(" recorded an issue") || rest.starts_with(" failed after "));
        let detail = line.split_once("  ").filter(|(mark, text)| !mark.is_empty() && !mark.is_ascii() && !text.starts_with("Test ") && !text.starts_with("Suite "));
        let (name, text, issue) = match (said, detail, &open) {
            (Some((name, rest)), _, _) => (name, line.split_once("Test ").map_or(line, |(_, all)| all), rest.starts_with(" recorded an issue")),
            (None, Some((_, text)), Some(name)) => (name.clone(), text, true),
            _ => {
                open = None;
                continue;
            }
        };
        let kept = out.entry(name.clone()).or_default();
        if !kept.is_empty() {
            kept.push('\n');
        }
        kept.push_str(text.trim_end());
        open = issue.then_some(name);
    }
    out
}

pub fn said_failed(ended: &mut Ended, ids: &[String], module: &str, output: &str) {
    let leaf = |id: &str| id.strip_prefix(module).and_then(|r| r.strip_prefix('.')).map(|r| r.rsplit('/').next().unwrap_or(r).to_string());
    let bare = |name: &str| name.split('(').next().unwrap_or(name).to_string();
    let named: BTreeSet<String> = output.lines().filter_map(printed).map(|(name, _)| name).filter(|n| !n.starts_with('"')).collect();
    let mut failed: Vec<(String, String)> = testing_failed(output).into_iter().collect();
    failed.sort_by_key(|(name, _)| name.starts_with('"'));
    for (name, lines) in failed {
        let open: Vec<&String> = ids.iter().filter(|id| id.ends_with(')') && !ended.contains_key(*id)).collect();
        let some = |keep: &dyn Fn(&str) -> bool| -> Vec<&String> { open.iter().copied().filter(|id| leaf(id).is_some_and(|l| keep(&l))).collect() };
        let mut can = if name.starts_with('"') { some(&|l| !named.contains(l)) } else { some(&|l| l == name) };
        if can.is_empty() && !name.starts_with('"') {
            can = some(&|l| bare(l) == bare(&name));
        }
        let matched = !can.is_empty();
        if !matched {
            can = open.clone();
        }
        let ends = lines.lines().filter(|l| l.contains(" failed after ")).count().max(1);
        let sure = can.len() <= ends;
        let why = if sure { String::new() } else {
            let all: Vec<&str> = can.iter().map(|id| id.as_str()).collect();
            format!(
                "the run stopped before Swift Testing wrote its results, and its console says a test printed as {name} \
                 failed; Jin cannot tell which of {} it was, so none of them passes: run them again", all.join(", ")
            )
        };
        let outcome = if sure { "fail" } else { "error" };
        for id in can {
            ended.insert(id.clone(), End { reported: matched && sure, outcome: outcome.into(), seconds: 0.0, output: lines.clone(), why: why.clone() });
        }
    }
}

pub fn said_passed(ended: &mut Ended, ids: &[String], module: &str, output: &str) {
    let leaf = |id: &str| id.strip_prefix(module).and_then(|r| r.strip_prefix('.')).map(|r| r.rsplit('/').next().unwrap_or(r).to_string());
    let printed_ends: Vec<(String, &str)> = output.lines().filter(|line| !line.contains("Test case passing ")).filter_map(printed).collect();
    let mut passed: BTreeMap<String, f64> = BTreeMap::new();
    for (name, rest) in &printed_ends {
        if name.starts_with('"') || printed_ends.iter().any(|(other, said)| other == name && !said.starts_with(" passed after ") && !said.starts_with(" started.")) {
            continue;
        }
        if let Some(after) = rest.strip_prefix(" passed after ") {
            let seconds = after.split_whitespace().next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
            passed.insert(name.clone(), seconds);
        }
    }
    for (name, seconds) in passed {
        let can: Vec<&String> = ids.iter().filter(|id| id.ends_with(')') && !ended.contains_key(*id) && leaf(id).as_deref() == Some(name.as_str())).collect();
        if let [id] = can[..] {
            ended.insert(id.clone(), End { reported: true, outcome: "pass".into(), seconds, output: String::new(), why: String::new() });
        }
    }
}

#[cfg(test)]
#[path = "console_tests.rs"]
mod tests;
