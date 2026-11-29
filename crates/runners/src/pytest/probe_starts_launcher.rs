//! `probe_starts_launcher`: whether the pytest version probe asks through the run's launcher words.

use procio::Cmd;

use super::pytest_version_probe::pytest_version_probe;
use crate::run::program_base_name;

/// Whether `pytest_version_probe` asks `tool` its version for a run of `base` through a launcher, which can make an
/// environment or run a project script: true exactly for `pytest` started by a Python launcher other than a `python`
/// program (`poetry run pytest`, `pipenv run --system pytest`, `uv run pytest`, `env CI=1 pytest`). False for any
/// other tool, for a program whose base name starts with `python` (`python3 -m pytest` is asked
/// `python3 -m pytest --version`), and for a run whose program is pytest itself or whose pytest word no launcher
/// starts (`make pytest`). Read from the probe itself, so the two never disagree: for any program but a `python` one,
/// the probe repeats launcher words before `--version` only when a launcher starts pytest, and is a bare `--version`
/// otherwise.
pub(crate) fn probe_starts_launcher(tool: &str, base: &Cmd) -> bool {
    !program_base_name(&base.program.to_string_lossy()).starts_with("python")
        && pytest_version_probe(tool, base, &|_| None).1.len() > 1
}
