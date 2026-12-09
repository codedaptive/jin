use std::ffi::OsString;

use procio::Cmd;

use super::pytest_version_probe::pytest_version_probe;

/// The tool asked, the run's program and arguments, the expected probe program and arguments.
type Row<'a> = (&'a str, &'a str, &'a [&'a str], &'a str, &'a [&'a str]);

// The launcher rows ask through the run's own words because the launcher itself answers for itself, not for pytest:
// `poetry --version` prints "Poetry (version 2.5.1)" (poetry_starts.rs), which parse_version does not read, while a
// run of `poetry run pytest` on this Mac recorded pytest's own "9.1.1" through the probe (tests/launchers).

#[test]
fn asks_the_program_the_run_starts() {
    let python312 = "/usr/bin/python3.12";
    let rows: [Row; 15] = [
        ("pytest", "pytest", &["-q"], "pytest", &["--version"]),
        ("pytest", ".venv/bin/pytest", &[], ".venv/bin/pytest", &["--version"]),
        ("pytest", "python3", &["-m", "pytest"], "python3", &["-m", "pytest", "--version"]),
        ("pytest", python312, &["-X", "dev", "-m", "pytest"], python312, &["-m", "pytest", "--version"]),
        ("pytest", "python", &["-m", "pytest"], "python", &["-m", "pytest", "--version"]),
        ("pytest", "C:\\Python312\\python.exe", &["-m", "pytest"], "C:\\Python312\\python.exe", &["-m", "pytest", "--version"]),
        ("jq", "python3", &["-m", "pytest"], "jq", &["--version"]),
        ("pytest", "poetry", &["run", "pytest", "-v"], "poetry", &["run", "pytest", "--version"]),
        ("pytest", "pipenv", &["run", "--system", "pytest", "-q"], "pipenv", &["run", "--system", "pytest", "--version"]),
        ("pytest", "pdm", &["run", "pytest"], "pdm", &["run", "pytest", "--version"]),
        ("pytest", "hatch", &["run", "pytest"], "hatch", &["run", "pytest", "--version"]),
        ("pytest", "uv", &["run", "pytest"], "uv", &["run", "pytest", "--version"]),
        ("pytest", "env", &["CI=1", "pytest", "-q"], "env", &["CI=1", "pytest", "--version"]),
        ("pytest", "poetry", &["run", "python", "-m", "pytest"], "poetry", &["run", "python", "-m", "pytest", "--version"]),
        ("pytest", "make", &["pytest"], "make", &["--version"]),
    ];
    for (tool, program, run_args, probe_program, probe_args) in rows {
        let base = Cmd { args: run_args.iter().map(OsString::from).collect(), ..Cmd::new(program) };
        let expected =
            Some((OsString::from(probe_program), probe_args.iter().map(OsString::from).collect::<Vec<_>>()));
        assert_eq!(pytest_version_probe(tool, &base, &|_| None), expected, "{tool} for {program}");
    }
}
