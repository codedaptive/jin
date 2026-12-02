use crate::text::strip_colour;

/// How many of a failed build's errors are kept: the first ones, which caused the rest.
const KEEP: usize = 5;
/// How many lines after an error's header rustc's ` --> file:line:col` pointer may come.
const POINTER_WITHIN: usize = 3;
/// The starts of cargo's and nextest's reports of failing tests, which are not build errors.
const TEST_FAILURES: &[&str] = &["error: test failed", "error: test run failed", "error: no tests to run"];

/// The first errors of a build that failed, or None when the code built. Colour is stripped first. The build
/// failed when a line starts `error: could not compile` or `error: aborting due to`, or a rustc error header
/// starts a line: `error[E0308]: ...`, or `error: ...` with a ` --> ` pointer under it. cargo's and nextest's own
/// reports of failing tests (`error: test failed, to rerun pass ...`, `error: test run failed`,
/// `error: 2 targets failed:`) never count, and a test's printed `error:` line counts only in a build that failed
/// by those signs. Each error is its header line, joined by a space to its ` --> ` line when one follows within
/// three lines. cargo's closing lines (`could not compile`, `aborting due to`) are listed only when there is no
/// other error to give.
pub fn build_errors(output: &str) -> Option<Vec<String>> {
    let plain = strip_colour(output);
    let lines: Vec<&str> = plain.lines().collect();
    let mut errors = Vec::new();
    let mut closing = Vec::new();
    let mut compile_error = false;
    for (index, line) in lines.iter().enumerate() {
        let line = line.trim_end();
        if is_closing(line) {
            closing.push(line.to_string());
            continue;
        }
        if !is_header(line) {
            continue;
        }
        let pointer = pointer_below(&lines[index + 1..]);
        compile_error |= line.starts_with("error[E") || pointer.is_some();
        errors.push(match pointer {
            Some(pointer) => format!("{line} {pointer}"),
            None => line.to_string(),
        });
    }
    if !compile_error && closing.is_empty() {
        return None;
    }
    let mut found = if errors.is_empty() { closing } else { errors };
    found.truncate(KEEP);
    Some(found)
}

/// cargo's or rustc's line that closes a failed build.
fn is_closing(line: &str) -> bool {
    line.starts_with("error: could not compile") || line.starts_with("error: aborting due to")
}

/// An error header that is not a report of failing tests.
fn is_header(line: &str) -> bool {
    if line.starts_with("error[E") {
        return true;
    }
    let Some(text) = line.strip_prefix("error: ") else { return false };
    let targets_failed = text.starts_with(|c: char| c.is_ascii_digit())
        && (text.contains(" target failed") || text.contains(" targets failed"));
    !targets_failed && !TEST_FAILURES.iter().any(|start| line.starts_with(start))
}

/// The ` --> file:line:col` line, trimmed, among the next few lines, stopping at the next error header.
fn pointer_below<'a>(following: &[&'a str]) -> Option<&'a str> {
    following
        .iter()
        .take(POINTER_WITHIN)
        .take_while(|line| !line.starts_with("error"))
        .map(|line| line.trim())
        .find(|line| line.starts_with("--> "))
}
