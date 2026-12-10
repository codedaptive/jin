use receipts::{Outcome, Verdict};

use super::{build_errors, ran_no_tests, BROKEN_PHRASES};
use crate::broken::find_broken;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

/// The reason of a run that exits 0 with none of the lines `has_known_line` looks for.
const UNREAD: &str = "the output has none of the lines the swift runner reads: XCTest's 'Executed N tests', \
Swift Testing's 'Test run with N tests' or 'No matching test cases were run'";

/// The outcome of a swift check's finished run, from its log, read line by line, its exit code and its test `entries`
/// (`read_tests`) (spec s9, s10). The log may come from either SwiftPM build system (native or Swift Build); both are
/// read the same way. The first that applies: a line with one of the swift runner's broken phrases, a full-disk line
/// (`find_broken`'s) or the check's `broken_when` is `broken`, that line the reason; a run killed by a signal
/// (`exit_code` None) is `broken`; a build that failed (an exit code other than 0, which SwiftPM gives one with
/// `error: Build failed`, and errors `build_errors` reads) is `failed`, its reason `the build failed: ` and those first
/// errors joined by `; ` on one line, checked before failed tests since a failed build leaves its tests unrun; a
/// failed test is `failed` whatever the exit code, and any other exit code than 0 is `failed`, both with an empty
/// reason; a run whose log, colour stripped, has none of the lines the reader knows (XCTest's `Executed N tests`,
/// Swift Testing's `Test run with N tests`, `No matching test cases were run`) is `broken`, since nothing shows
/// whether tests ran; a run in which no test ran is `no tests`; anything else is `proven`. The reason is empty but for
/// `broken` and a failed build; the outcome carries `exit_code` as given. `hung` is decided by `run_check`, which
/// knows it stopped the run; `not available` by `run_check` for a tool missing before the run, and by `read_exited`
/// (`cannot_execute`) for an exited run naming a program outside the repository. `read_exited` then lets
/// `cannot_execute` replace a non-zero exit's outcome for exit 126 or 127, or cargo's could-not-execute line, unless a
/// broken phrase broke the run.
pub fn swift_verdict(
    log: &RunLog<'_>,
    exit_code: Option<i32>,
    broken_when: &[String],
    entries: &[TestEntry],
) -> Outcome {
    let outcome = |verdict, reason: String| Outcome { verdict, reason, exit_code };
    if let Some(reason) = find_broken(log.plain_lines(), BROKEN_PHRASES, broken_when) {
        return outcome(Verdict::Broken, reason);
    }
    let Some(code) = exit_code else {
        return outcome(Verdict::Broken, "the run was killed by a signal".to_string());
    };
    if let Some(errors) = (code != 0).then(|| build_errors(log)).flatten() {
        return outcome(Verdict::Failed, format!("the build failed: {}", errors.join("; ")));
    }
    if code != 0 || entries.iter().any(|entry| entry.outcome == TestOutcome::Failed) {
        return outcome(Verdict::Failed, String::new());
    }
    if !has_known_line(log) {
        return outcome(Verdict::Broken, UNREAD.to_string());
    }
    outcome(if ran_no_tests(log, entries) { Verdict::NoTests } else { Verdict::Proven }, String::new())
}

/// True when the log, read line by line without colour, has an XCTest summary (a line starting `Executed N test`),
/// Swift Testing's run line (`Test run with N test`, after a symbol glyph, so anywhere in the line) or `No matching
/// test cases were run`.
fn has_known_line(log: &RunLog<'_>) -> bool {
    log.plain_lines().any(|line| {
        line.trim().strip_prefix("Executed ").is_some_and(counts_tests)
            || line.split_once("Test run with ").is_some_and(|(_, rest)| counts_tests(rest))
            || line.contains("No matching test cases were run")
    })
}

/// True when `text` starts with a number then ` test`, as in `1 test` or `3 tests`.
fn counts_tests(text: &str) -> bool {
    let digits = text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    digits > 0 && text[digits..].starts_with(" test")
}
