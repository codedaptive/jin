//! Works out a test check's runner from its command, when the file names none.

use crate::{launcher_for, program_base_name};

/// The runner `run` implies, by the program's base name (`program_base_name`: `C:\tools\poetry.exe` is `poetry`) and
/// the words after it; `None` when nothing matches.
/// `cargo` with a later `test` or `nextest` is `cargo`. Launchers are read through: `npx`, `pnpm`, `yarn`,
/// `bunx` and `bun x` give `jest` or `vitest`; `poetry`, `pipenv`, `pdm`, `hatch` and `rye` are read through their
/// `LAUNCHERS` row and give `pytest` only through its subcommand, `run`, when the command after it runs pytest.
pub fn runner_from_run(run: &[String]) -> Option<&'static str> {
    let (first, rest) = run.split_first()?;
    let program = program_base_name(first);
    let has = |word: &str| rest.iter().any(|w| w == word);
    match program {
        "cargo" if has("test") || has("nextest") => Some("cargo"),
        "swift" if has("test") => Some("swift"),
        "xcodebuild" if has("test") => Some("xcodebuild"),
        "pytest" => Some("pytest"),
        "python" | "python3" if rest.windows(2).any(|w| w[0] == "-m" && w[1] == "pytest") => Some("pytest"),
        "go" if has("test") => Some("go"),
        "jest" => Some("jest"),
        "vitest" => Some("vitest"),
        "npx" | "pnpm" | "yarn" | "bunx" => jest_or_vitest(rest),
        // `bun run vitest` and `bun vitest` run a package script first, and `bun test` is bun's own runner.
        "bun" if rest.first().is_some_and(|w| w == "x") => jest_or_vitest(&rest[1..]),
        "poetry" | "pipenv" | "pdm" | "hatch" | "rye" => launched_pytest(program, rest),
        _ => None,
    }
}

/// The first of `jest` or `vitest` among a package runner's words.
fn jest_or_vitest(words: &[String]) -> Option<&'static str> {
    words.iter().find_map(|w| match w.as_str() {
        "jest" => Some("jest"),
        "vitest" => Some("vitest"),
        _ => None,
    })
}

/// `pytest` when a Python launcher's words are options with their values, its row's subcommand, options with their
/// values or `--`, then a command that runs pytest. Only the row's valued lists are read: any other option word is
/// passed over as one word.
fn launched_pytest(launcher: &str, rest: &[String]) -> Option<&'static str> {
    let row = launcher_for(launcher)?;
    let sub = skip_options(rest, row.valued_before, false)?;
    if rest[sub] != row.subcommand {
        return None;
    }
    let command = &rest[sub + 1..];
    let start = skip_options(command, row.valued_after, row.selections)?;
    runner_from_run(&command[start..]).filter(|r| *r == "pytest")
}

/// The index of the first word that is not an option, or `None` when the words run out first. A bare name in
/// `valued` takes the next word too; `name=value` and any other word starting with `-` (`--` included, or `+` when
/// `plus`) is one word, so an unlisted flag is passed over rather than refused.
fn skip_options(words: &[String], valued: &[&str], plus: bool) -> Option<usize> {
    let mut i = 0;
    loop {
        let word = words.get(i)?;
        if !(word.starts_with('-') || (plus && word.starts_with('+'))) {
            return Some(i);
        }
        i += if valued.contains(&word.as_str()) { 2 } else { 1 };
    }
}

#[cfg(test)]
#[path = "runner_from_run_tests.rs"]
mod runner_from_run_tests;
