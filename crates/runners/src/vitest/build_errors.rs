use crate::text::strip_colour;

/// How many errors are kept: the first ones, since a file that fails to load usually takes others down with it.
const KEEP: usize = 5;

/// The first errors of a run in which a test file failed to load or vitest failed to start, or None when neither
/// happened. Colour is stripped first. A file that failed to load (a missing import, a syntax error) has a
/// `FAIL  <file> [ <file> ]` line, a project label allowed before the file, under which vitest prints its error;
/// each is that line, trimmed, joined by a space to the first non-empty line of the error. vitest prints one error
/// under the `FAIL` lines of every file that threw the same error. A config or setup that failed to load ends the run before any
/// file, under a `Startup Error` banner; it is the first non-empty line after the banner.
pub fn build_errors(output: &str) -> Option<Vec<String>> {
    let plain = strip_colour(output);
    let lines: Vec<&str> = plain.lines().map(str::trim).collect();
    let mut errors = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let first_after = || {
            lines[index + 1..]
                .iter()
                .find(|after| !after.is_empty() && !is_file_failure(after))
                .copied()
                .unwrap_or("")
        };
        if is_file_failure(line) {
            errors.push(format!("{line} {}", first_after()).trim_end().to_string());
        } else if line.starts_with('⎯') && line.contains("Startup Error") {
            errors.push(first_after().to_string());
        }
    }
    errors.truncate(KEEP);
    (!errors.is_empty()).then_some(errors)
}

/// A trimmed `FAIL  [<project>] <file> [ <file> ]` line; a test's `FAIL` line has ` > ` before its name, which may
/// itself end in brackets.
fn is_file_failure(line: &str) -> bool {
    line.starts_with("FAIL ") && line.ends_with(" ]") && line.contains(" [ ") && !line.contains(" > ")
}
