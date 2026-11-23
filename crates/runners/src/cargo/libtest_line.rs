use crate::TestOutcome;

/// A libtest per-test result from one colour-free line, as (name, outcome), with `pending` holding the name of a
/// test whose start line came without its status. Running one test at a time, libtest prints `test <name> ... `
/// before it runs the test and the status after, so a child process the test starts can write onto that line and push the
/// status down to a line of its own, sometimes after more child lines:
/// - `test <name> ... ok | FAILED | ignored[, reason]` is the result, and clears `pending`;
/// - `test <name> ... <anything else>`, nothing included, is a start line: it sets `pending` to the name and gives
///   None; a bench line (`test <name> ... bench: ...`) gives None and clears `pending`;
/// - a line that is only a status (`ok`, `FAILED`, `ignored`, `ignored, <reason>`) completes the pending test and
///   takes `pending`, or gives None when nothing is pending;
/// - any other line is the child's output: None, `pending` left as it is.
///
/// Limits: a child that itself prints a bare status line while a test is pending gives that test that status, and
/// a second start line replaces the first one's pending name, losing it. `unread_results` compares libtest's
/// summary with what was read, so a result lost or misread this way makes the run broken.
pub(crate) fn libtest_line(line: &str, pending: &mut Option<String>) -> Option<(String, TestOutcome)> {
    let line = line.trim();
    if let Some(rest) = line.strip_prefix("test ") {
        let split = rest.split_once(" ... ").or_else(|| rest.strip_suffix(" ...").map(|name| (name, "")));
        if let Some((name, status)) = split {
            let name = name.trim().to_string();
            let status = status.trim();
            let outcome = status_outcome(status);
            *pending = (outcome.is_none() && !status.starts_with("bench:")).then(|| name.clone());
            return outcome.map(|outcome| (name, outcome));
        }
    }
    // Alone on its line, `ignored` is the word or the word and `, <reason>`; a child's `ignoredly` is not a status.
    let ignored_word = line == "ignored" || line.starts_with("ignored, ");
    let outcome = status_outcome(line).filter(|_| ignored_word || !line.starts_with("ignored"))?;
    pending.take().map(|name| (name, outcome))
}

/// The outcome a libtest status stands for: `ok`, `FAILED`, or one starting `ignored` (which may carry a reason).
fn status_outcome(status: &str) -> Option<TestOutcome> {
    match status {
        "ok" => Some(TestOutcome::Passed),
        "FAILED" => Some(TestOutcome::Failed),
        status if status.starts_with("ignored") => Some(TestOutcome::Skipped),
        _ => None,
    }
}
