//! `could_not_execute`: the program cargo says it could not execute, and why.

use crate::text::RunLog;

// cargo 1.100.1's text, taken from real runs: what starts and ends its line for a program cargo itself could not
// start (a `RUSTC_WRAPPER` or test runner that is missing or not executable), the `(never executed)` form with its
// os error, and for a child that exited 126, which cargo prints the same whether the child's own launcher (a shell)
// could not start its program or the program itself exited 126. A line matches only from its start, as cargo
// prints it (`error: ` or, under `Caused by:`, two spaces), so a test's own output holding the same words mid-line
// cannot trip it.
const NEVER_EXECUTED: (&str, &str) = ("could not execute process `", "` (never executed)");
const EXIT_126: (&str, &str) = ("process didn't exit successfully: `", "` (exit status: 126)");
const STARTS: [&str; 2] = ["error: ", "  "];

/// The program cargo could not execute, the reason, and the os error cargo gave, from the first of cargo's own
/// lines in `log` (colour stripped) saying so: `could not execute process `<cmd>` (never executed)` or
/// `process didn't exit successfully: `<cmd>` (exit status: 126)`, each after `error: ` or two spaces. The program is
/// `<cmd>`'s first word. For the first, a program cargo itself could not start, the cause is the first later line
/// ending `(os error N)`, trimmed: the reason is `cargo could not execute <program>: <cause>` and the os error is
/// `Some(N)`; with no such line, `cargo could not execute <program>` and `None`. The second is cargo's line for a
/// child that exited 126, printed the same whether the child's own launcher (a shell) could not start its program
/// or the program itself exited 126: its reason is `cargo could not execute <program>: exit status 126` and the os
/// error `None`. `None` when no line is one of cargo's.
pub(crate) fn could_not_execute(log: &RunLog<'_>) -> Option<(String, String, Option<i32>)> {
    let mut lines = log.plain_lines();
    let (program, never_executed) = lines.by_ref().find_map(|line| {
        let rest = STARTS.iter().find_map(|start| line.strip_prefix(start))?;
        let named = |(head, tail): (&str, &str)| rest.strip_prefix(head)?.strip_suffix(tail);
        let (cmd, never_executed) = match named(NEVER_EXECUTED) {
            Some(cmd) => (cmd, true),
            None => (named(EXIT_126)?, false),
        };
        Some((cmd.split_whitespace().next()?.to_owned(), never_executed))
    })?;
    if !never_executed {
        let reason = format!("cargo could not execute {program}: exit status 126");
        return Some((program, reason, None));
    }
    let cause = lines.map(|line| line.trim().to_owned()).find_map(|line| os_error(&line).map(|code| (line, code)));
    let (reason, os_error) = match cause {
        Some((cause, code)) => (format!("cargo could not execute {program}: {cause}"), Some(code)),
        None => (format!("cargo could not execute {program}"), None),
    };
    Some((program, reason, os_error))
}

/// The N of a line ending `(os error N)`.
fn os_error(line: &str) -> Option<i32> {
    line.strip_suffix(')')?.rsplit_once("(os error ")?.1.parse().ok()
}
