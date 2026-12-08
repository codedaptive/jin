use super::is_place::is_place;
use crate::text::RunLog;

/// How many of a failed build's errors are kept: the first ones, which caused the rest.
const KEEP: usize = 5;
/// The starts of SwiftPM's lines that close a failed build.
const CLOSING: &[&str] =
    &["error: Build failed", "error: fatalError", "error: emit-module command failed", "error: compile command failed"];

/// The first errors of a build that failed, or None when the log shows none, read in one pass line by line without
/// colour, stopping once it has them. An
/// error is a compiler diagnostic, a line starting `<path>:<line>:<col>: error: `, trimmed; the same diagnostic
/// printed twice (the emit-module and the compile steps both report it) is kept once. XCTest's assertion lines
/// (`<path>:<line>: error: -[...] : ...`) have no column, so they are never build errors; the compiler's source
/// snippet under a diagnostic repeats it after `|- `, which does not start the line. SwiftPM's closing lines
/// (`error: Build failed`, `error: fatalError`, ...) are listed only when there is no diagnostic to give.
pub fn build_errors(log: &RunLog<'_>) -> Option<Vec<String>> {
    let mut errors: Vec<String> = Vec::new();
    let mut closing = Vec::new();
    for line in log.plain_lines() {
        if errors.len() == KEEP {
            break;
        }
        let line = line.trim();
        if is_diagnostic(line) {
            if !errors.iter().any(|seen| seen == line) {
                errors.push(line.to_string());
            }
        } else if closing.len() < KEEP && CLOSING.iter().any(|start| line.starts_with(start)) {
            closing.push(line.to_string());
        }
    }
    let mut found = if errors.is_empty() { closing } else { errors };
    found.truncate(KEEP);
    (!found.is_empty()).then_some(found)
}

/// A compiler error header: `<path>:<line>:<col>: error: <message>`.
fn is_diagnostic(line: &str) -> bool {
    line.split_once(": error: ").is_some_and(|(head, _)| is_place(head))
}
