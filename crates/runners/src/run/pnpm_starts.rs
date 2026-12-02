//! Where `pnpm` and `pnpx` start a program, read from pnpm 11.1.3 on this machine.
//!
//! `pnpm help exec`: "Usage: pnpm [-r] [-c] exec <command> [args...]", "Run a shell command in the context of a
//! project", with `-C, --dir <dir>`, `-r, --recursive`, `-c, --shell-mode`, `-w, --workspace-root`, `-y, --yes`,
//! `--[no-]color`, `--aggregate-output`, `--loglevel <level>`, `--parallel`, `--stream`, `--use-stderr`,
//! `--report-summary`, `-F, --filter <pattern>`, `--filter-prod <pattern>`, `--fail-if-no-match`,
//! `--changed-files-ignore-pattern <pattern>` and `--test-pattern <pattern>`. pnpm stops reading options at the word
//! `exec` (its argument parser lists `exec` in `escapeArgs`), so the next word is the command as written; `pnpm exec
//! --help` runs a command named `--help`.
//!
//! `pnpm dlx --help`: "Usage: pnpm dlx <command> [args...]", with `--allow-build`, `--package` (both string options
//! in pnpm's dlx option types), `-c, --shell-mode`, `--reporter <name>` and `-s, --silent`. pnpm reads options after
//! `dlx` up to the command word. `pnpx --help` prints the same help: the `pnpx` bin is `pnpm dlx`.
//!
//! `pnpm --help` lists `run` ("Runs a defined package script") among the commands. A bare `pnpm <name>` that is not a
//! pnpm command falls back to `run`: it runs the package script of that name if there is one, and only otherwise the
//! program (pnpm's `run` handler falls back to `exec`), so it gives None, as do `pnpm run x` and `pnpm test`.
//! `-c`/`--shell-mode` runs a command string through a shell, so it gives None too.

use super::option_words::option_words;
use super::program_base_name::program_base_name;

const GLOBAL_FLAGS: &[&str] = &[
    "-r",
    "--recursive",
    "-w",
    "--workspace-root",
    "-y",
    "--yes",
    "--color",
    "--no-color",
    "--aggregate-output",
    "--parallel",
    "--stream",
    "--use-stderr",
    "--report-summary",
    "--fail-if-no-match",
    "-s",
    "--silent",
];

const GLOBAL_VALUED: &[&str] = &[
    "-C",
    "--dir",
    "-F",
    "--filter",
    "--filter-prod",
    "--loglevel",
    "--reporter",
    "--changed-files-ignore-pattern",
    "--test-pattern",
];

const DLX_FLAGS: &[&str] = &["-s", "--silent"];

const DLX_VALUED: &[&str] = &["--allow-build", "--package", "--reporter"];

/// The index of the word naming the program `pnpm exec`, `pnpm dlx` or `pnpx` starts, for `run[at]` whose base name
/// is `pnpm` or `pnpx`, or None when the form cannot be read for certain: any other subcommand or a bare name (it may
/// run a script), a shell command (`-c`), an option word the help does not list, no command word, or a command word
/// after `exec` that starts with `-`.
pub(crate) fn pnpm_starts(run: &[String], at: usize) -> Option<usize> {
    if program_base_name(&run[at]) == "pnpx" {
        return dlx_command(run, at + 1);
    }
    let mut next = at + 1;
    loop {
        let word = run.get(next)?;
        match word.as_str() {
            "exec" => return run.get(next + 1).filter(|command| !command.starts_with('-')).map(|_| next + 1),
            "dlx" => return dlx_command(run, next + 1),
            _ => next += option_words(word, GLOBAL_FLAGS, GLOBAL_VALUED)?,
        }
    }
}

/// The command word of `pnpm dlx` whose options start at `run[from]`.
fn dlx_command(run: &[String], from: usize) -> Option<usize> {
    let mut next = from;
    loop {
        let word = run.get(next)?;
        if !word.starts_with('-') {
            return Some(next);
        }
        next += option_words(word, DLX_FLAGS, DLX_VALUED)?;
    }
}
