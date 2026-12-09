use crate::text::RunLog;

/// How many errors are kept: the first ones, since a file that fails to load usually takes others down with it.
const KEEP: usize = 5;

/// The first errors of a run in which a test file failed to load or vitest failed to start, or None when neither
/// happened, read in one pass line by line without colour, stopping once it has them. A file that failed to load (a
/// missing import, a syntax error) has a `FAIL  <file> [ <file> ]` line, a project label allowed before the file,
/// under which vitest prints its error; each is that line, trimmed, joined by a space to the first non-empty line of
/// the error. vitest prints one error under the `FAIL` lines of every file that threw the same error. A config or
/// setup that failed to load ends the run before any file, under a `Startup Error` banner; it is the first non-empty
/// line after the banner.
pub fn build_errors(log: &RunLog<'_>) -> Option<Vec<String>> {
    let mut errors: Vec<String> = Vec::new();
    // Errors read up to the first line after them, which each ends with: a failed file's line and a space, or
    // nothing for a start that failed.
    let mut waiting: Vec<String> = Vec::new();
    for line in log.plain_lines() {
        if errors.len() >= KEEP {
            break;
        }
        let line = line.trim();
        let file_failure = is_file_failure(line);
        if !line.is_empty() && !file_failure {
            errors.extend(waiting.drain(..).map(|start| format!("{start}{line}").trim_end().to_string()));
        }
        if errors.len() + waiting.len() >= KEEP {
            continue;
        }
        if file_failure {
            waiting.push(format!("{line} "));
        } else if line.starts_with('⎯') && line.contains("Startup Error") {
            waiting.push(String::new());
        }
    }
    errors.extend(waiting.into_iter().map(|start| start.trim_end().to_string()));
    errors.truncate(KEEP);
    (!errors.is_empty()).then_some(errors)
}

/// A trimmed `FAIL  [<project>] <file> [ <file> ]` line; a test's `FAIL` line has ` > ` before its name, which may
/// itself end in brackets.
fn is_file_failure(line: &str) -> bool {
    line.starts_with("FAIL ") && line.ends_with(" ]") && line.contains(" [ ") && !line.contains(" > ")
}
