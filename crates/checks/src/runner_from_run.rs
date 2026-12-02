//! Works out a test check's runner from its command, when the file names none.

/// The runner `run` implies, by the program's base name and the words after it; `None` when nothing matches.
/// `cargo` with a later `test` or `nextest` is `cargo`. Launchers are read through: `npx`, `pnpm`, `yarn`,
/// `bunx` and `bun x` give `jest` or `vitest`; `poetry`, `pipenv`, `pdm`, `hatch` and `rye` give `pytest`
/// only through their `run` subcommand, when the command after it runs pytest.
pub fn runner_from_run(run: &[String]) -> Option<&'static str> {
    let (first, rest) = run.split_first()?;
    let program = first.rsplit('/').next().unwrap_or(first);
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
        _ => launched_pytest(program, rest),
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

// Each launcher's options that take the next word as their value, as its own reader in the runners lane
// lists them: before `run` and after it.
const POETRY_VALUED: &[&str] = &["-P", "--project", "-C", "--directory"];
const PIPENV_BEFORE: &[&str] = &["--pypi-mirror", "--python"];
const PDM_BEFORE: &[&str] = &["-c", "--config"];
const PDM_AFTER: &[&str] = &["-p", "--project", "-k", "--skip", "--env", "--env-file", "--working-dir"];
const HATCH_BEFORE: &[&str] = &["-e", "--env", "-p", "--project", "--data-dir", "--cache-dir", "--config"];
const RYE_BEFORE: &[&str] = &["--env-file"];
const RYE_AFTER: &[&str] = &["--pyproject"];

/// A Python launcher's valued options before `run`, its valued options after `run`, and whether a `+` word after
/// `run` is an option (hatch's `+py=3.10`); `None` for a program that is not one of the launchers.
fn launcher_options(launcher: &str) -> Option<(&'static [&'static str], &'static [&'static str], bool)> {
    match launcher {
        "poetry" => Some((POETRY_VALUED, POETRY_VALUED, false)),
        "pipenv" => Some((PIPENV_BEFORE, &[], false)),
        "pdm" => Some((PDM_BEFORE, PDM_AFTER, false)),
        "hatch" => Some((HATCH_BEFORE, &[], true)),
        "rye" => Some((RYE_BEFORE, RYE_AFTER, false)),
        _ => None,
    }
}

/// `pytest` when a Python launcher's words are options with their values, `run`, options with their values or
/// `--`, then a command that runs pytest.
fn launched_pytest(launcher: &str, rest: &[String]) -> Option<&'static str> {
    let (before, after, plus) = launcher_options(launcher)?;
    let sub = skip_options(rest, before, false)?;
    if rest[sub] != "run" {
        return None;
    }
    let command = &rest[sub + 1..];
    let start = skip_options(command, after, plus)?;
    runner_from_run(&command[start..]).filter(|r| *r == "pytest")
}

/// The index of the first word that is not an option, or `None` when the words run out first. A bare name in
/// `valued` takes the next word too; `name=value` and any other word starting with `-` (or `+` when `plus`) is
/// one word, so an unlisted flag is passed over rather than refused.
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
