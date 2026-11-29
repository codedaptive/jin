use std::ffi::OsString;

use procio::Cmd;

use super::probe_starts_launcher::probe_starts_launcher;

#[test]
fn starts_a_launcher_only_for_pytest_through_one() {
    let rows: [(&str, &str, &[&str], bool); 11] = [
        ("pytest", "poetry", &["run", "pytest", "-v"], true),
        ("pytest", "pipenv", &["run", "--system", "pytest"], true),
        ("pytest", "pdm", &["run", "pytest"], true),
        ("pytest", "hatch", &["run", "pytest"], true),
        ("pytest", "uv", &["run", "pytest"], true),
        ("pytest", "env", &["CI=1", "pytest"], true),
        ("pytest", "pytest", &["-q"], false),
        ("pytest", ".venv/bin/pytest", &[], false),
        ("pytest", "python3", &["-m", "pytest"], false),
        ("pytest", "make", &["pytest"], false),
        ("jq", "poetry", &["run", "pytest"], false),
    ];
    for (tool, program, args, expected) in rows {
        let base = Cmd { args: args.iter().map(OsString::from).collect(), ..Cmd::new(program) };
        assert_eq!(probe_starts_launcher(tool, &base), expected, "{tool} for {program} {args:?}");
    }
}
