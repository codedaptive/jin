use super::is_python_launcher::is_python_launcher;
use crate::run::tool_at;

/// The check's `run` words with one word added right after the pytest word, so the run prints one `PASSED`, `FAILED`
/// or `SKIPPED` line per test with its node id, and its results are read into one entry per test (spec s10). The
/// pytest word is the program (the first word) when its base name is `pytest` (`pytest`, `.venv/bin/pytest`); else,
/// when the program is a Python launcher (`is_python_launcher`), the word the launcher starts, when its base name is
/// `pytest` (`python -m pytest`, `uv run --frozen pytest`); the rule is `tool_at`'s. Any other `pytest` word is not
/// pytest: `make pytest` is a make target, `tox -e pytest` a tox environment and `python script.py pytest` an argument
/// of the script; given `-v`, make would read it as `--version` and run no test.
/// pytest's verbosity is the run's `v`s less its `q`s, counted over the words after the pytest word: each `v` of a word
/// that is `-` and then only `v`s (`-v` one, `-vv` two) and one for `--verbose`, less each `q` of a word that is `-`
/// and then only `q`s (`-q` one, `-qq` two) and one for `--quiet`. The added word is `-` and as many `v`s as bring that
/// net level to `-v`'s: `pytest tests` runs as `pytest -v tests`, `pytest -q tests` as `pytest -vv -q tests`,
/// `pytest -q -v` as `pytest -v -q -v`.
/// `-v`, not `-rA`: `-rA` names a skipped test only by its file and line, so its name would be lost.
/// The words come back unchanged when there is no pytest word, when the run already nets `-v`'s level or above
/// (`pytest -v tests`, `pytest -vv -q`), or when a word after the pytest word is `--verbosity` or `--verbosity=<n>`:
/// that sets the level outright, and the run keeps it. Only the words are seen: a `-q` in an ini file's `addopts` is
/// not counted, so that run nets 0 and prints no per-test lines.
pub(crate) fn report_command(run: &[String]) -> Vec<String> {
    let Some(index) = tool_at(run, "pytest", is_python_launcher) else {
        return run.to_vec();
    };
    let after = &run[index + 1..];
    if after.iter().any(|word| word == "--verbosity" || word.starts_with("--verbosity=")) {
        return run.to_vec();
    }
    let quiet: usize = after.iter().map(|word| steps(word, 'q', "--quiet")).sum();
    let raised: usize = after.iter().map(|word| steps(word, 'v', "--verbose")).sum();
    let added = (1 + quiet).saturating_sub(raised);
    let mut words = run.to_vec();
    if added > 0 {
        words.insert(index + 1, format!("-{}", "v".repeat(added)));
    }
    words
}

/// How many steps one word moves pytest's verbosity by `flag`: the `flag`s of `-<flag>`, `-<flag><flag>`, ..., one
/// for the long form, else none.
fn steps(word: &str, flag: char, long: &str) -> usize {
    if word == long {
        1
    } else {
        only_repeated(word, flag)
    }
}

/// The length after `-` when the word is `-` and then only `flag`s; else 0.
fn only_repeated(word: &str, flag: char) -> usize {
    word.strip_prefix('-').filter(|rest| rest.chars().all(|c| c == flag)).map_or(0, str::len)
}
