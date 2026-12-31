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
    let mut lines = Vec::new();
    if no_store {
        lines.push("no store yet in this folder".into());
    }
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
    file_lines(not_known, level, &mut lines);
    (output(tests, not_known, tests_not_known, json), lines)
}

fn file_lines(not_known: &[NotKnown], level: Option<&str>, lines: &mut Vec<String>) {
    let mut unchecked = 0usize;
    let mut unusable = 0usize;
    for NotKnown { path, reason } in not_known {
        match reason {
            Reason::Never => lines.push(format!("{path}: no stored results; prove lists and runs its tests")),
            Reason::Changed => lines.push(format!("{path}: changed since its stored results; prove runs them again")),
            Reason::Unreadable => lines.push(format!("{path}: its stored results cannot be read")),
            Reason::NoLevel => lines.push(format!("{path}: its tests have no level to run at (rule 3.5)")),
            Reason::Level => {
                if let Some(level) = level {
                    lines.push(format!("{path}: tested only above {level}"));
                }
            }
            Reason::Unplaced => lines.push(format!("{path}: its tests are not placed yet; prove lists them")),
            Reason::NotChecked => unchecked += 1,
            Reason::StoreUnusable => unusable += 1,
        }
    }
    match unchecked {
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

fn output(tests: &[Value], not_known: &[NotKnown], tests_not_known: &[(String, Reason)], json: bool) -> String {
    if json {
        let entries: Vec<_> = not_known.iter().map(|entry| {
            json!({"path": entry.path, "reason": entry.reason.word()})
        }).collect();
        let left: Vec<_> = tests_not_known.iter().map(|(test, reason)| {
            json!({"test": test, "reason": reason.word()})
        }).collect();
        return format!("{}\n", json!({"version": 1, "tests": tests, "not_known": entries, "tests_not_known": left}));
    }
    tests.iter().map(|t| {
        format!(
            "{} {} {}\n",
            t["file"].as_str().unwrap_or(""),
            t["outcome"].as_str().unwrap_or(""),
            t["test"].as_str().unwrap_or("")
        )
    }).collect()
}
