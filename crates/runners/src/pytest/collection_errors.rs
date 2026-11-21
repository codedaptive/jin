use crate::text::strip_colour;

/// How many collection errors are kept: the first ones, as cargo's runner keeps a failed build's first errors.
const KEEP: usize = 5;
/// The start of the section pytest prints for each file it could not collect, after its `_` rule.
const SECTION: &str = "ERROR collecting ";

/// pytest's "the build failed": the first collection errors in `output`, colour stripped first, or None when there
/// is none. A collection error is a short-summary line `ERROR <path>` (no `::`: a test's own error names its node
/// id) or a section header `_____ ERROR collecting <path> _____`; the summary lines are given when there are any,
/// else the headers. Each error is one line, `ERROR <path> - <message>`: the summary's message when it has one
/// (pytest 9 prints none), else the last `E ` line of the path's section (`ModuleNotFoundError: No module named
/// 'x'`), else the line as pytest printed it. With no line naming a path, pytest's `Interrupted: N errors during
/// collection` is the one error given.
pub fn collection_errors(output: &str) -> Option<Vec<String>> {
    let plain = strip_colour(output);
    let sections = sections(&plain);
    let summary: Vec<(&str, Option<&str>)> = plain.lines().filter_map(summary_error).collect();
    let mut errors: Vec<String> = if summary.is_empty() {
        sections.iter().map(|(path, message)| one_line(path, *message, SECTION)).collect()
    } else {
        summary.iter().map(|(path, message)| one_line(path, message.or(message_of(&sections, path)), "ERROR ")).collect()
    };
    if errors.is_empty() {
        let interrupted = plain.lines().map(|line| line.trim().trim_matches('!').trim());
        errors.extend(interrupted.filter(|line| line.starts_with("Interrupted: ")).map(str::to_string).take(1));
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

/// Each `ERROR collecting <path>` section's path and its last `E ` line's text, in output order. A section runs
/// to the next line that starts with `_` or `=`.
fn sections(plain: &str) -> Vec<(&str, Option<&str>)> {
    let mut found: Vec<(&str, Option<&str>)> = Vec::new();
    let mut open = false;
    for line in plain.lines() {
        if line.starts_with('_') || line.starts_with('=') {
            let header = line.trim_matches('_').trim().strip_prefix(SECTION);
            open = header.is_some();
            found.extend(header.map(|path| (path, None)));
        } else if let (true, Some(text), Some(last)) = (open, line.strip_prefix("E "), found.last_mut()) {
            last.1 = Some(text.trim());
        }
    }
    found
}

/// The message of `path`'s section, when it has one.
fn message_of<'a>(sections: &[(&str, Option<&'a str>)], path: &str) -> Option<&'a str> {
    sections.iter().find(|(section, _)| *section == path).and_then(|(_, message)| *message)
}
