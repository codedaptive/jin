use crate::text::RunLog;

/// How many of a failed build's errors are kept: the first ones, which caused the rest.
const KEEP: usize = 5;
/// How many lines after an error's header rustc's ` --> file:line:col` pointer may come.
const POINTER_WITHIN: usize = 3;
/// The starts of cargo's and nextest's reports of failing tests, which are not build errors.
const TEST_FAILURES: &[&str] = &["error: test failed", "error: test run failed", "error: no tests to run"];

/// The first errors of a build that failed, or None when the code built, from `log` colour stripped. The build
/// failed when a line starts `error: could not compile` or `error: aborting due to`, or a rustc error header
/// starts a line: `error[E0308]: ...`, or `error: ...` with a ` --> ` pointer under it. cargo's and nextest's own
/// reports of failing tests (`error: test failed, to rerun pass ...`, `error: test run failed`,
/// `error: 2 targets failed:`) never count, and a test's printed `error:` line counts only in a build that failed
/// by those signs. Each error is its header line, joined by a space to its ` --> ` line when one follows within
/// three lines and before the next line starting `error`. cargo's closing lines (`could not compile`,
/// `aborting due to`) are listed only when there is no other error to give. The log is read once, holding the
/// errors kept and the one header whose pointer may still come.
pub fn build_errors(log: &RunLog<'_>) -> Option<Vec<String>> {
    let mut errors = Vec::new();
    let mut closing = Vec::new();
    let mut compile_error = false;
    // The last header read whose pointer may still come, and how many lines it may still come in.
    let mut waiting: Option<(String, usize)> = None;
    for line in log.plain_lines() {
        if let Some((header, left)) = waiting.take() {
            let below = line.trim();
            if below.starts_with("--> ") {
                compile_error = true;
                keep(&mut errors, format!("{header} {below}"));
            } else if left > 1 && !line.starts_with("error") {
                waiting = Some((header, left - 1));
            } else {
                keep(&mut errors, header);
            }
        }
        let line = line.trim_end();
        if is_closing(line) {
            keep(&mut closing, line.to_string());
        } else if is_header(line) {
            compile_error |= line.starts_with("error[E");
            waiting = Some((line.to_string(), POINTER_WITHIN));
        }
    }
    if let Some((header, _)) = waiting {
        keep(&mut errors, header);
    }
    if !compile_error && closing.is_empty() {
        return None;
    }
    Some(if errors.is_empty() { closing } else { errors })
}

/// Adds `error` to `list` while it holds fewer than `KEEP`.
fn keep(list: &mut Vec<String>, error: String) {
    if list.len() < KEEP {
        list.push(error);
    }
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
