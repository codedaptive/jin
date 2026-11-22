//! Where `npx` starts its program, read from npm 11.20.0 on this machine.
//!
//! `npx --help` prints npm exec's usage: `npm exec -- <pkg>[@<version>] [args...]`,
//! `npm exec --package=<pkg>[@<version>] -- <cmd> [args...]` and `npm exec -c '<cmd> [args...]'`, with the options
//! `--package <package-spec>`, `-c|--call <call>`, `-w|--workspace <workspace-name>`, `--workspaces` (alias `--ws`),
//! `--include-workspace-root`, `--allow-scripts <package-list>`, `--strict-allow-scripts` and
//! `--dangerously-allow-all-scripts`. `npm help exec` adds: "When run via the npx binary, all flags and options must
//! be set prior to any positional arguments"; a prompt "can be suppressed by providing either --yes or --no";
//! "Suppress this prompt with the -y or --yes option"; "The -p argument is ... shorthand for --package in npx"; and
//! `prefer-online`, `prefer-offline` and `offline`. npx's own `bin/npx-cli.js` stops reading options at `--` or at
//! the first word not starting with `-`, and runs `npm exec -- <that word> ...`.
//!
//! The first positional word is the package (`npx vitest run`) or, with `--package`, the command itself; either way
//! it names what runs. `-c`/`--call` runs a command string, and an option not listed above may take the next word as
//! its value or not, so both give None.

use super::option_words::option_words;

const FLAGS: &[&str] = &[
    "--yes",
    "-y",
    "--no",
    "--workspaces",
    "--ws",
    "--include-workspace-root",
    "--strict-allow-scripts",
    "--dangerously-allow-all-scripts",
    "--prefer-online",
    "--prefer-offline",
    "--offline",
];

const VALUED: &[&str] = &["--package", "-p", "--workspace", "-w", "--allow-scripts"];

/// The index of the word naming the program `npx` at `run[at]` starts, or None when the form cannot be read for
/// certain: a command string (`-c`), an option npx's help does not list, or no program word.
pub(crate) fn npx_starts(run: &[String], at: usize) -> Option<usize> {
    let mut next = at + 1;
    loop {
        let word = run.get(next)?;
        if word == "--" {
            return run.get(next + 1).map(|_| next + 1);
        }
        if !word.starts_with('-') {
            return Some(next);
        }
        next += option_words(word, FLAGS, VALUED)?;
    }
}
