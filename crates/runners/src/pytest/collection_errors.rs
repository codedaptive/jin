use crate::text::RunLog;

/// How many collection errors are kept: the first ones, as cargo's runner keeps a failed build's first errors.
const KEEP: usize = 5;
/// The start of the section pytest prints for each file it could not collect, after its `_` rule.
const SECTION: &str = "ERROR collecting ";

/// pytest's "the build failed": the first collection errors in a pytest run's log, read in one pass line by line
/// without colour, or None when there is none. A collection error is a short-summary line `ERROR <path>` (no `::`:
/// a test's own error names its node id) or a section header `_____ ERROR collecting <path> _____`; the summary
/// lines are given when there are any, else the headers. Each error is one line, `ERROR <path> - <message>`: the
/// summary's message when it has one (pytest 9 prints none), else the last `E ` line of the path's section
/// (`ModuleNotFoundError: No module named 'x'`), else the line as pytest printed it. With no line naming a path,
/// pytest's `Interrupted: N errors during collection` is the one error given. Only the first summary lines are
/// kept; every section is, one path and one message each, since pytest prints the sections before the summary
/// that says which of them it names.
pub fn collection_errors(log: &RunLog<'_>) -> Option<Vec<String>> {
    let mut summary: Vec<(String, Option<String>)> = Vec::new();
    let mut sections: Vec<(String, Option<String>)> = Vec::new();
    let mut open = false;
    let mut interrupted: Option<String> = None;
    for line in log.plain_lines() {
        if let Some((path, message)) = summary_error(&line).filter(|_| summary.len() < KEEP) {
            summary.push((path.to_string(), message.map(str::to_string)));
        }
        open = section_line(&line, open, &mut sections);
        if interrupted.is_none() {
            let text = line.trim().trim_matches('!').trim();
            interrupted = text.starts_with("Interrupted: ").then(|| text.to_string());
        }
    }
    let mut errors: Vec<String> = if summary.is_empty() {
        sections.iter().map(|(path, message)| one_line(path, message.as_deref(), SECTION)).collect()
    } else {
        let message = |(path, given): &(String, Option<String>)| given.clone().or_else(|| message_of(&sections, path));
        summary.iter().map(|error| one_line(&error.0, message(error).as_deref(), "ERROR ")).collect()
    };
    if errors.is_empty() {
        errors.extend(interrupted);
    }
    errors.truncate(KEEP);
    (!errors.is_empty()).then_some(errors)
}

/// `ERROR <path> - <message>`, or with no message `<start><path>` as pytest printed it.
fn one_line(path: &str, message: Option<&str>, start: &str) -> String {
    match message {
        Some(message) => format!("ERROR {path} - {message}"),
        None => format!("{start}{path}"),
    }
}

/// A short-summary collection error, `ERROR test_b.py[ - message]`: its path and message. The path holds a `.` or
/// `/`, so a printed `ERROR connecting` is not one.
fn summary_error(line: &str) -> Option<(&str, Option<&str>)> {
    let rest = line.trim_end().strip_prefix("ERROR ")?;
    let (path, message) = match rest.split_once(" - ") {
        Some((path, message)) => (path, Some(message)),
        None => (rest, None),
    };
    let path_like = path.contains(['.', '/']) && !path.contains("::") && !path.contains(char::is_whitespace);
    path_like.then_some((path, message))
}

/// Reads one line into `sections`, each `ERROR collecting <path>` section's path and its last `E ` line's text, in
/// output order, given whether a section is `open`; whether one is open after it. A section runs to the next line
/// that starts with `_` or `=`.
fn section_line(line: &str, open: bool, sections: &mut Vec<(String, Option<String>)>) -> bool {
    if line.starts_with('_') || line.starts_with('=') {
        let header = line.trim_matches('_').trim().strip_prefix(SECTION);
        sections.extend(header.map(|path| (path.to_string(), None)));
        return header.is_some();
    }
    if let (true, Some(text), Some(last)) = (open, line.strip_prefix("E "), sections.last_mut()) {
        last.1 = Some(text.trim().to_string());
    }
    open
}

/// The message of `path`'s section, when it has one.
fn message_of(sections: &[(String, Option<String>)], path: &str) -> Option<String> {
    sections.iter().find(|(section, _)| section == path).and_then(|(_, message)| message.clone())
}
