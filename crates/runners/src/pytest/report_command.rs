use super::is_python_launcher::is_python_launcher;
use crate::run::tool_at;

/// The check's `run` words with `-v` added right after the pytest word, so a check written plainly names every test
/// it ran, one `-v` line each. The pytest word is the program (the first word) when its base name is `pytest`
/// (`pytest`, `.venv/bin/pytest`); else, when the program is a Python launcher (`is_python_launcher`), the word the
/// launcher starts, when its base name is `pytest` (`python -m pytest`, `uv run --frozen pytest`); the rule is
/// `tool_at`'s. Any other `pytest` word is not pytest: `make pytest` is a make target, `tox -e pytest` a tox
/// environment and `python script.py pytest` an argument of the script; given `-v`, make would read it as
/// `--version` and run no test.
/// `-v`, not `-rA`: `-rA` names a skipped test only by its file and line, so its name would be lost.
/// The words come back unchanged when there is no pytest word, or when a word after it already sets the verbosity:
/// one that is `-` and then only `v`s or only `q`s (`-v`, `-vv`, `-q`, `-qq`), `--verbose`, `--quiet`,
/// `--verbosity` or `--verbosity=<n>`. A run that sets `-q` keeps the user's choice and names only what pytest
/// prints then. Only the words are seen: a `-q` in an ini file's `addopts` is not, so that run is given `-v` too.
pub(crate) fn report_command(run: &[String]) -> Vec<String> {
    match tool_at(run, "pytest", is_python_launcher) {
        Some(index) if !run[index + 1..].iter().any(|word| sets_verbosity(word)) => {
            let mut words = run.to_vec();
            words.insert(index + 1, "-v".to_string());
            words
        }
        _ => run.to_vec(),
    }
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
