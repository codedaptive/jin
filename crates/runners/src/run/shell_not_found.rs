//! `shell_not_found`: the line in which a shell says it could not find the program it was asked to start.

use std::path::Path;

use crate::text::RunLog;

/// The endings a shell or `env` gives a program it could not find, after `<prefix>: <program>`: sh and bash's
/// `command not found`, env's and the shells' `No such file or directory`, and dash's `not found`.
const SUFFIXES: [&str; 3] = [": command not found", ": not found", NO_SUCH_FILE];

/// The ending any program gives a file it could not open (`cat: x: No such file or directory`), so it counts only
/// after a shell's or `env`'s prefix (`shell_prefix`).
const NO_SUCH_FILE: &str = ": No such file or directory";

/// The base names of the programs whose `<name>: <program>: No such file or directory` is a not-found line.
const SHELLS: [&str; 6] = ["sh", "bash", "dash", "zsh", "ksh", "env"];

/// What zsh starts its not-found line's program with: `zsh: command not found: <program>`.
const ZSH: &str = "zsh: command not found: ";

/// The last line of `log` (colour stripped, its end trimmed) in which a shell says it could not find a program, and
/// that program with its `'` or `` ` `` quotes stripped. A line is `<prefix>: <program><suffix>` for a suffix of
/// `SUFFIXES`, the program being what lies between the last `: ` before the suffix and the suffix (so
/// `sh: 1: foo: not found` names `foo`), or zsh's `zsh: command not found: <program>`. With `NO_SUCH_FILE` the prefix
/// must be a shell's or `env`'s (`shell_prefix`), so `cat: x: No such file or directory` is not one. cargo's
/// `  No such file or directory (os error 2)` is not one either: it does not end with the suffix. `None` when no line
/// is.
pub(crate) fn shell_not_found(log: &RunLog<'_>) -> Option<(String, String)> {
    log.plain_lines().filter_map(|line| {
        let line = line.trim_end();
        named_program(line).map(|program| (line.to_owned(), program.trim_matches(['\'', '`']).to_owned()))
    }).last()
}

/// The program `line` names as not found, when it is a shell's not-found line.
fn named_program(line: &str) -> Option<&str> {
    if let Some(program) = line.strip_prefix(ZSH) {
        return Some(program).filter(|program| !program.is_empty());
    }
    let head = SUFFIXES.iter().find_map(|suffix| line.strip_suffix(suffix))?;
    let (prefix, program) = head.rsplit_once(": ")?;
    if line.ends_with(NO_SUCH_FILE) && !shell_prefix(prefix) {
        return None;
    }
    Some(program).filter(|program| !program.is_empty())
}

/// Whether `prefix` is a shell's or `env`'s: its base name is one of `SHELLS` (`sh`, `/bin/bash`), or it ends in
/// bash's script form `: line <N>` (`./run.sh: line 3`).
fn shell_prefix(prefix: &str) -> bool {
    let script_line = prefix
        .rsplit_once(": line ")
        .is_some_and(|(_, number)| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()));
    let name = Path::new(prefix).file_name().and_then(|name| name.to_str());
    script_line || name.is_some_and(|name| SHELLS.contains(&name))
}
