use std::ffi::OsString;
use std::path::Path;

use procio::Cmd;

/// The program and arguments that ask pytest its version for a run of `base`: the program the run itself starts,
/// so the version recorded is the pytest that ran. A program whose base name starts with `python` (`python3 -m
/// pytest`) is asked `-m pytest --version`; any other (`pytest`, `.venv/bin/pytest`) is asked `--version`. pytest is
/// the one tool `pytest_versions` asks, so `_tool` is always `pytest`.
pub(crate) fn pytest_version_probe(
    _tool: &str,
    base: &Cmd,
    _inherited: &dyn Fn(&str) -> Option<OsString>,
) -> (OsString, Vec<OsString>) {
    let python = Path::new(&base.program)
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with("python"));
    let args: &[&str] = if python { &["-m", "pytest", "--version"] } else { &["--version"] };
    (base.program.clone(), args.iter().map(OsString::from).collect())
}
