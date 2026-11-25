use std::ffi::OsString;

use procio::Cmd;

use crate::run::program_base_name;

/// The program and arguments that ask `tool` its version for a run of `base`. For `pytest`: the program the run
/// itself starts, so the version recorded is the pytest that ran. A program whose base name starts with `python`
/// (`python3 -m pytest`) is asked `-m pytest --version`; any other (`pytest`, `.venv/bin/pytest`) is asked
/// `--version`. Any other tool, such as a declared one: itself with `--version`.
pub(crate) fn pytest_version_probe(
    tool: &str,
    base: &Cmd,
    _inherited: &dyn Fn(&str) -> Option<OsString>,
) -> (OsString, Vec<OsString>) {
    if tool != "pytest" {
        return (tool.into(), vec!["--version".into()]);
    }
    let args: &[&str] = if program_base_name(&base.program.to_string_lossy()).starts_with("python") {
        &["-m", "pytest", "--version"]
    } else {
        &["--version"]
    };
    (base.program.clone(), args.iter().map(OsString::from).collect())
}
