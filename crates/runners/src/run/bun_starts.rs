//! Where `bunx` and `bun x` start a program, read from bun 1.4.5 on this machine.
//!
//! `bun --help`: "Usage: bun <command> [...flags] [...args]", with `x  bun-repl  Execute a package binary (CLI),
//! installing if needed (bunx)` and `run  ./my-script.ts  Execute a file with Bun` / `dev  Run a package.json script`.
//! `bun x --help`: "Usage: bunx [flags] <package><@version> [flags and arguments for the package]", with the flags
//! `--bun`, `-p, --package <package>`, `--no-install`, `--cwd <path>`, `--env-file <file>`,
//! `--minimum-release-age <seconds>`, `--registry <url>`, `--ca <cert>, --cafile <path>`, `--trust`,
//! `--ignore-scripts`, `--verbose` and `--silent`. The first word that is not one of these names the package; an
//! option not listed, or `--`, gives None.
//!
//! Live: `bunx --no-install vitest ...` and `bun x --no-install vitest ...` passed every later word to vitest
//! verbatim, a `--bun` after the package included, and ran vitest even where package.json had a script named vitest;
//! `bunx --cwd=<dir> ...` took the `name=value` form.
//!
//! Script rule: `bunx` and `bun x` start only the program, so they are the certain form, and every other `bun` form
//! gives None: `bun run <name>` and a bare `bun <name>` run a package.json script of that name first (live: a script
//! named vitest ran with `run -t pat` appended), and `bun test` is bun's own test runner. Only `x` directly after
//! `bun` is read: an option before it (`bun --bun x`) gives None.

use super::command_word::command_word;
use super::program_base_name::program_base_name;

const FLAGS: &[&str] = &["--bun", "--no-install", "--trust", "--ignore-scripts", "--verbose", "--silent"];

const VALUED: &[&str] = &[
    "-p",
    "--package",
    "--cwd",
    "--env-file",
    "--minimum-release-age",
    "--registry",
    "--ca",
    "--cafile",
];

/// The index of the word naming the program `bunx` or `bun x` at `run[at]` starts, or None when the form cannot be
/// read for certain: any other `bun` form, an option `bun x --help` does not list, `--`, or no package word.
pub(crate) fn bun_starts(run: &[String], at: usize) -> Option<usize> {
    let next = if program_base_name(&run[at]) == "bunx" {
        at + 1
    } else {
        run.get(at + 1).filter(|word| *word == "x").map(|_| at + 2)?
    };
    command_word(run, next, FLAGS, VALUED)
}
