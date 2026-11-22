/// Programs that start another program named later in the run: `uv run pytest`, `env X=1 pytest`. A name starting
/// with `python` (`python`, `python3`, `python3.12`) is one too: `python -m pytest`.
const LAUNCHERS: &[&str] = &["py", "uv", "uvx", "poetry", "pipenv", "pdm", "hatch", "rye", "pipx", "env"];

/// The check's `run` words with `-v` added right after the pytest word, so a check written plainly names every test
/// it ran, one `-v` line each. The pytest word is the program (the first word) when its base name is `pytest`
/// (`pytest`, `.venv/bin/pytest`); else, when the program is a Python launcher (its base name starts with `python`,
/// or is one of `LAUNCHERS`), the first later word whose base name is `pytest` (`python -m pytest`,
/// `uv run --frozen pytest`). Under any other program a `pytest` word is not pytest: `make pytest` is a make target
/// and `tox -e pytest` a tox environment; given `-v`, make would read it as `--version` and run no test.
/// `-v`, not `-rA`: `-rA` names a skipped test only by its file and line, so its name would be lost.
/// The words come back unchanged when there is no pytest word, or when a word after it already sets the verbosity:
/// one that is `-` and then only `v`s or only `q`s (`-v`, `-vv`, `-q`, `-qq`), `--verbose`, `--quiet`,
/// `--verbosity` or `--verbosity=<n>`. A run that sets `-q` keeps the user's choice and names only what pytest
/// prints then. Only the words are seen: a `-q` in an ini file's `addopts` is not, so that run is given `-v` too.
pub(crate) fn report_command(run: &[String]) -> Vec<String> {
    match pytest_at(run) {
        Some(index) if !run[index + 1..].iter().any(|word| sets_verbosity(word)) => {
            let mut words = run.to_vec();
            words.insert(index + 1, "-v".to_string());
            words
        }
        _ => run.to_vec(),
    }
}

/// Where the pytest word is, by the rule `report_command` gives.
fn pytest_at(run: &[String]) -> Option<usize> {
    let program = base_name(run.first()?);
    if program == "pytest" {
        return Some(0);
    }
    if !(program.starts_with("python") || LAUNCHERS.contains(&program)) {
        return None;
    }
    run.iter().skip(1).position(|word| base_name(word) == "pytest").map(|at| at + 1)
}

/// The word after its last `/`.
fn base_name(word: &str) -> &str {
    word.rsplit_once('/').map_or(word, |(_, base)| base)
}

/// Whether one word sets pytest's verbosity.
fn sets_verbosity(word: &str) -> bool {
    let repeated =
        |flag: char| word.strip_prefix('-').is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c == flag));
    repeated('v')
        || repeated('q')
        || matches!(word, "--verbose" | "--quiet" | "--verbosity")
        || word.starts_with("--verbosity=")
}
