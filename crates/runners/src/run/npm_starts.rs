//! Where `npm` starts a program, read from npm 11.20.0 on this machine.
//!
//! `npm exec --help` gives the usage `npm exec -- <pkg>[@<version>] [args...]`,
//! `npm exec --package=<pkg>[@<version>] -- <cmd> [args...]`, `npm exec -c '<cmd> [args...]'` and "alias: x"; its
//! options are the ones `npx_starts` reads, since npx is `npm exec` (npx's `bin/npx-cli.js` inserts `exec`). Two
//! differences, from `npm help exec`: "The -p argument is a shorthand for --parseable in npm, but shorthand for
//! --package in npx", and without `--` npm also reads options after the program ("npm will parse the --package option
//! first"; "The double-hyphen character is recommended to explicitly tell npm to stop parsing command line options").
//!
//! Any other subcommand (`npm test`, `npm run x`, `npm run-script x`) runs a package script, not a program, so gives
//! None.

use super::npx_starts::npx_starts;

/// The index of the word naming the program `npm exec` or `npm x` at `run[at]` starts, or None when the form cannot be
/// read for certain: another subcommand, `-p` (a flag to npm, a valued option to npx), any form npx_starts cannot
/// read, or an option word after the program and before any `--`, which npm itself would read (it may be `--call`).
pub(crate) fn npm_starts(run: &[String], at: usize) -> Option<usize> {
    let exec = at + 1;
    if !matches!(run.get(exec)?.as_str(), "exec" | "x") {
        return None;
    }
    let program = npx_starts(run, exec)?;
    let before = &run[exec + 1..program];
    if before.iter().any(|word| word == "-p" || word.starts_with("-p=")) {
        return None;
    }
    if before.iter().any(|word| word == "--") {
        return Some(program);
    }
    run[program + 1..]
        .iter()
        .take_while(|word| *word != "--")
        .all(|word| !word.starts_with('-'))
        .then_some(program)
}
