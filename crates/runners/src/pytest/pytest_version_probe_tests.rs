use std::ffi::OsString;

use procio::Cmd;

use super::pytest_version_probe::pytest_version_probe;

#[test]
fn asks_the_program_the_run_starts() {
    // (the run's program and arguments, the expected probe arguments)
    let rows: [(&str, &[&str], &[&str]); 5] = [
        ("pytest", &["-q"], &["--version"]),
        (".venv/bin/pytest", &[], &["--version"]),
        ("python3", &["-m", "pytest"], &["-m", "pytest", "--version"]),
        ("/usr/bin/python3.12", &["-X", "dev", "-m", "pytest"], &["-m", "pytest", "--version"]),
        ("python", &["-m", "pytest"], &["-m", "pytest", "--version"]),
    ];
    for (program, run_args, probe_args) in rows {
        let base = Cmd { args: run_args.iter().map(OsString::from).collect(), ..Cmd::new(program) };
        let expected = (OsString::from(program), probe_args.iter().map(OsString::from).collect::<Vec<_>>());
        assert_eq!(pytest_version_probe("pytest", &base, &|_| None), expected, "{program}");
    }
}
