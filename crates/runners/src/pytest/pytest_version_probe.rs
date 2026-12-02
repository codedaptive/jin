use std::ffi::OsString;

use procio::Cmd;

use super::is_python_launcher::is_python_launcher;
use crate::run::tool_at;
use checks::program_base_name;

/// The program and arguments that ask `tool` its version for a run of `base`. For `pytest`: the pytest the run
/// itself starts, so the version recorded is the pytest that ran. A program whose base name starts with `python`
/// (`python3 -m pytest`) is asked `-m pytest --version`. A run through Python launchers (`poetry run pytest`,
/// `pipenv run --system pytest`, `env CI=1 pytest`, `poetry run python -m pytest`) is asked with its own words up to
/// and including the pytest word, then `--version`, so the probe goes through the same launchers; only a run's
/// versions ask such a probe (`probe_starts_launcher` tells it apart, and `versions_with` skips it otherwise). The
/// probe runs with the run's environment, so a launcher setting the check's env carries (such as one that skips
/// making a virtualenv) applies to the probe too. Any other program (`pytest`, `.venv/bin/pytest`, or a run whose
/// pytest word is not started by a launcher, such as `make pytest`) is asked `--version`. Any other tool, such as a
/// declared one: itself with `--version`.
pub(crate) fn pytest_version_probe(
    tool: &str,
    base: &Cmd,
    _inherited: &dyn Fn(&str) -> Option<OsString>,
) -> (OsString, Vec<OsString>) {
    if tool != "pytest" {
        return (tool.into(), vec!["--version".into()]);
    }
    let program = base.program.clone();
    if program_base_name(&program.to_string_lossy()).starts_with("python") {
        return (program, ["-m", "pytest", "--version"].iter().map(OsString::from).collect());
    }
    let run: Vec<String> =
        std::iter::once(&base.program).chain(&base.args).map(|w| w.to_string_lossy().into_owned()).collect();
    match tool_at(&run, "pytest", is_python_launcher) {
        Some(i) if i > 0 => (program, base.args[..i].iter().cloned().chain(["--version".into()]).collect()),
        _ => (program, vec!["--version".into()]),
    }
}
