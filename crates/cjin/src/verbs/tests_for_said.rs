use super::not_known::NotKnown;
use super::not_known_reason::Reason;
use serde_json::{json, Value};

pub(super) fn tests_for_said(
    tests: &[Value],
    not_known: &[NotKnown],
    tests_not_known: &[(String, Reason)],
    json: bool,
    level: Option<&str>,
    no_store: bool,
) -> (String, Vec<String>) {
    let text = if json {
        let entries: Vec<_> = not_known.iter().map(|entry| {
            json!({"path": entry.path, "reason": entry.reason.word()})
        }).collect();
        let left: Vec<_> = tests_not_known.iter().map(|(test, reason)| {
            json!({"test": test, "reason": reason.word()})
        }).collect();
        format!("{}\n", json!({"version": 1, "tests": tests, "not_known": entries, "tests_not_known": left}))
    } else {
        tests.iter().map(|t| {
            format!(
                "{} {} {}\n",
                t["file"].as_str().unwrap_or(""),
                t["outcome"].as_str().unwrap_or(""),
                t["test"].as_str().unwrap_or("")
            )
        }).collect()
    };
    let mut lines = Vec::new();
    if no_store {
        lines.push("no store yet in this folder".into());
    }
    test_counts(&mut lines, tests_not_known);
    messages(&mut lines, not_known, level);
    (text, lines)
}

fn test_counts(lines: &mut Vec<String>, tests_not_known: &[(String, Reason)]) {
    let counted = |word| tests_not_known.iter().filter(|(_, reason)| *reason == word).count();
    let (unplaced, unreadable) = (counted(Reason::Unplaced), counted(Reason::Unreadable));
    match unplaced {
        0 => {}
        1 => lines.push("1 test left out: its file is not known until a prove stores it.".into()),
        n => lines.push(format!("{n} tests left out: their files are not known until a prove stores them.")),
    }
    match unreadable {
        0 => {}
        1 => lines.push("1 test left out: its stored results cannot be read.".into()),
        n => lines.push(format!("{n} tests left out: their stored results cannot be read.")),
    }
}

fn messages(lines: &mut Vec<String>, not_known: &[NotKnown], level: Option<&str>) {
    let mut late = 0;
    let mut unusable = 0;
    for NotKnown { path, reason } in not_known {
        match reason {
            Reason::Never => lines.push(format!("{path}: no stored results; prove lists and runs its tests")),
            Reason::Changed => lines.push(format!("{path}: changed since its stored results; prove runs them again")),
            Reason::Unreadable => lines.push(format!("{path}: its stored results cannot be read")),
            Reason::NoLevel => lines.push(format!("{path}: its tests have no level to run at (rule 3.5)")),
            Reason::Level => lines.extend(level.map(|word| format!("{path}: tested only above {word}"))),
            Reason::Unplaced => lines.push(format!("{path}: its tests are not placed yet; prove lists them")),
            Reason::NotChecked => late += 1,
            Reason::StoreUnusable => unusable += 1,
        }
    }
    counts(lines, late, unusable);
}

fn counts(lines: &mut Vec<String>, late: usize, unusable: usize) {
    match late {
        0 => {}
        1 => lines.push("1 file left out because it was not checked in time; the same command checks it again".into()),
        n => lines.push(format!("{n} files left out because they were not checked in time; the same command checks them again")),
    }
    match unusable {
        0 => {}
        1 => lines.push("1 file left out because Jin could not use its store; the same command checks it again".into()),
        n => lines.push(format!("{n} files left out because Jin could not use its store; the same command checks them again")),
    }
}
