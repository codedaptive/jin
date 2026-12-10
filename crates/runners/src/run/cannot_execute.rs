//! `cannot_execute`: the outcome of a run that exited because a program it started could not be executed.

use receipts::{Outcome, Verdict};

use super::in_repository_but::in_repository_but;
use super::shell_not_found::shell_not_found;
use crate::broken::find_broken;
use crate::cargo::could_not_execute;
use crate::text::RunLog;

/// What a line of a run's log holds when the system would not execute a program (exit 126): not permitted, not a
/// program, a format it cannot load, a `#!` interpreter that is not there.
const NOT_EXECUTED: [&str; 4] = ["Permission denied", "cannot execute", "Exec format error", "bad interpreter"];

/// The outcome of a run that exited with `code` because a program could not be executed, with `code` as its exit
/// code; `None` when the run says no such thing, so its reader's outcome stands. A program not in the repository
/// (`inside` says which are) is `not available`, naming it, as a machine lacking an installed tool (spec s7, s9), only
/// when it is missing: exit 127 with a shell's not-found line, or cargo's os error 2. Every other exit this names is
/// `broken`, saying nothing about the code (spec s9), with the reasons below. An exit 0 is always `None`, and so is a
/// run that printed a broken phrase (`find_broken`: the runner's `phrases`, the check's `broken_when` or a full-disk
/// line; `phrases` are the reader's as listed, so a go line `module_absent` reads as the code's fault counts too): it
/// keeps its reader's outcome whatever its exit, `broken` with that phrase's line unless the reader reads the line
/// otherwise, even when a program in the repository also failed (spec s10, s20 item 8). Else, in order:
/// - cargo said it could not execute a program (`could_not_execute`): `not available` naming the program when its os
///   error is 2 (missing) and it is not inside; `broken` with `<program> is in the repository but missing: <reason>`
///   when its os error is 2 and it is inside, or `<program> is in the repository but cannot be executed: <reason>`
///   when it is inside and its os error is 13; else `broken` with cargo's reason.
/// - exit 126: when `program` (the program the run started) is inside, `broken` with
///   `<program> is in the repository but cannot be executed: exit 126`, naming `program` even when the line names
///   another file; else `broken` with `exit 126: the program could not be executed`. Either is followed by `: <line>`
///   for the log's last line (colour stripped, trimmed) holding one of `NOT_EXECUTED`.
/// - exit 127: the shell's not-found line (`shell_not_found`) names a program: `not available` naming it when it is
///   not inside, else `broken` with `<program> is in the repository but missing: <line>`; with no such line, `broken`
///   with `exit 127 with no line from the shell naming a program it could not find`.
pub(crate) fn cannot_execute(
    code: i32,
    log: &RunLog<'_>,
    program: &str,
    inside: &dyn Fn(&str) -> bool,
    phrases: &[&str],
    broken_when: &[String],
) -> Option<Outcome> {
    if code == 0 || find_broken(log.plain_lines(), phrases, broken_when).is_some() {
        return None;
    }
    let outcome = |verdict, reason| Some(Outcome { verdict, reason, exit_code: Some(code) });
    if let Some((program, reason, os_error)) = could_not_execute(log) {
        return match (os_error, inside(&program)) {
            (Some(2), false) => outcome(Verdict::NotAvailable, program),
            (Some(2), true) => outcome(Verdict::Broken, inside_but(&program, "missing", &reason)),
            // Os error 13 is the system refusing to execute a program it found, most often for want of an exec bit
            // (also a folder without search permission, or a noexec mount).
            (Some(13), true) => outcome(Verdict::Broken, inside_but(&program, "cannot be executed", &reason)),
            _ => outcome(Verdict::Broken, reason),
        };
    }
    match code {
        126 => outcome(Verdict::Broken, exit_126_reason(program, log, inside)),
        127 => {
            let (verdict, reason) = exit_127(log, inside);
            outcome(verdict, reason)
        }
        _ => None,
    }
}

/// The reason for an exit 126 of `program`, worded by whether it is inside the repository, then followed by `: <line>`
/// for the log's last line holding one of `NOT_EXECUTED`, when there is one.
fn exit_126_reason(program: &str, log: &RunLog<'_>, inside: &dyn Fn(&str) -> bool) -> String {
    let reason = if inside(program) {
        inside_but(program, "cannot be executed", "exit 126")
    } else {
        "exit 126: the program could not be executed".to_owned()
    };
    match log.plain_lines().filter(|line| NOT_EXECUTED.iter().any(|mark| line.contains(mark))).last() {
        Some(line) => format!("{reason}: {}", line.trim()),
        None => reason,
    }
}

/// The verdict and reason for an exit 127: `not available` naming the program the shell could not find when it is
/// outside the repository, else `broken`.
fn exit_127(log: &RunLog<'_>, inside: &dyn Fn(&str) -> bool) -> (Verdict, String) {
    match shell_not_found(log) {
        Some((_, program)) if !inside(&program) => (Verdict::NotAvailable, program),
        Some((line, program)) => (Verdict::Broken, inside_but(&program, "missing", &line)),
        None => (Verdict::Broken, "exit 127 with no line from the shell naming a program it could not find".to_owned()),
    }
}

/// The reason for a program inside the repository that `lack`s something: `<program> is in the repository but
/// <lack>: <why>`.
fn inside_but(program: &str, lack: &str, why: &str) -> String {
    format!("{}: {why}", in_repository_but(program, lack))
}
