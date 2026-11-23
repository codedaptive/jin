use super::is_python_launcher::is_python_launcher;
use crate::run::tool_at;

/// pytest's options that take their value as the next word. Any other short option is a flag (`-q`, `-x`).
const VALUED: &[&str] = &[
    "-c", "-o", "-p", "-r", "-W", "--rootdir", "--basetemp", "--confcutdir", "--junitxml", "--junit-xml",
    "--junit-prefix", "--tb", "--maxfail", "--durations", "--durations-min", "--capture", "--import-mode",
    "--log-level", "--log-file", "--log-format", "--log-date-format", "--log-cli-level", "--override-ini", "--color",
    "--code-highlight", "--ignore", "--ignore-glob", "--deselect", "--cov", "--cov-report",
    // pytest-xdist's: without them `-n 4` would leave `-n` taking the first node id as its value.
    "-n", "--numprocesses", "--dist", "--maxprocesses",
];

/// The check's `run` words narrowed to the named tests (spec s20 item 11, `--failed`; also `--only`), or None when
/// no test is named, the run does not start pytest, or a word cannot be told apart as an option's value or a path;
/// None runs the check whole. It is the runner's reach command too (s13 `--reach`): a test file Tessera names is a
/// pytest node id that names every test in the file, so `--reach` gives it the files as the names. The run starts
/// pytest when its program is pytest or the word a Python launcher (`is_python_launcher`) starts is pytest
/// (`tool_at`). Under any other program a `pytest` word is a make
/// target, a tox environment or a just recipe (`make pytest`, `tox -e pytest`), and node ids added to it would be
/// more targets, so that run is run whole. The names are pytest node ids (`tests/test_a.py::test_x[2-3]`); pytest
/// given node ids and no other path runs exactly those, so `--failed` runs exactly the failing rows. The words up to
/// and including the pytest word (`python3 -X dev -m pytest`, `uv run pytest`) are kept as they are. After it,
/// options are kept with their values, `-k` and `-m` are dropped with theirs (the node ids name the set exactly), and
/// paths are dropped, else pytest would run each whole path too. An unknown long option followed by a word not
/// starting with `-` is a value or a path, so None runs `run` whole rather than a wrong set. Then the names are added.
pub fn failed_command(run: &[String], names: &[String]) -> Option<Vec<String>> {
    if names.is_empty() {
        return None;
    }
    let start = tool_at(run, "pytest", is_python_launcher)? + 1;
    let mut words = run[..start].to_vec();
    let mut rest = run[start..].iter().peekable();
    while let Some(word) = rest.next() {
        let value_follows = rest.peek().is_some_and(|next| !next.starts_with('-'));
        match word.as_str() {
            "-k" | "-m" => {
                rest.next();
            }
            option if VALUED.contains(&option) => {
                words.push(word.clone());
                words.extend(rest.next().cloned());
            }
            option if option.starts_with("--") && !option.contains('=') && value_follows => return None,
            option if option.starts_with('-') => words.push(word.clone()),
            _ => {}
        }
    }
    words.extend(names.iter().cloned());
    Some(words)
}
