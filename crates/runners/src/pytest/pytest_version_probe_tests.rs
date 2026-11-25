use std::ffi::OsString;

use procio::Cmd;

use super::pytest_version_probe::pytest_version_probe;

/// The tool asked, the run's program and arguments, the expected probe program and arguments.
type Row<'a> = (&'a str, &'a str, &'a [&'a str], &'a str, &'a [&'a str]);

#[test]
fn asks_the_program_the_run_starts() {
    let python312 = "/usr/bin/python3.12";
    let rows: [Row; 7] = [
        ("pytest", "pytest", &["-q"], "pytest", &["--version"]),
        ("pytest", ".venv/bin/pytest", &[], ".venv/bin/pytest", &["--version"]),
        ("pytest", "python3", &["-m", "pytest"], "python3", &["-m", "pytest", "--version"]),
        ("pytest", python312, &["-X", "dev", "-m", "pytest"], python312, &["-m", "pytest", "--version"]),
        ("pytest", "python", &["-m", "pytest"], "python", &["-m", "pytest", "--version"]),
        ("pytest", "C:\\Python312\\python.exe", &["-m", "pytest"], "C:\\Python312\\python.exe", &["-m", "pytest", "--version"]),
        ("jq", "python3", &["-m", "pytest"], "jq", &["--version"]),
    ];
    for (tool, program, run_args, probe_program, probe_args) in rows {
        let base = Cmd { args: run_args.iter().map(OsString::from).collect(), ..Cmd::new(program) };
        let expected = (OsString::from(probe_program), probe_args.iter().map(OsString::from).collect::<Vec<_>>());
        assert_eq!(pytest_version_probe(tool, &base, &|_| None), expected, "{tool} for {program}");
    }
}
