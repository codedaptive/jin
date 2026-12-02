use std::ffi::OsString;

use procio::Cmd;

use super::vitest_version_probe::vitest_version_probe;

#[test]
fn vitest_is_asked_through_the_program_the_run_starts() {
    let rows: [(&str, &str, &str, &[&str]); 11] = [
        ("vitest", "vitest", "vitest", &["--version"]),
        ("vitest", "./node_modules/.bin/vitest", "./node_modules/.bin/vitest", &["--version"]),
        ("vitest", "/usr/local/bin/npx", "/usr/local/bin/npx", &["--no-install", "vitest", "--version"]),
        ("vitest", "C:\\x\\npx.cmd", "C:\\x\\npx.cmd", &["--no-install", "vitest", "--version"]),
        ("vitest", "pnpm", "pnpm", &["exec", "vitest", "--version"]),
        ("vitest", "yarn", "yarn", &["--silent", "exec", "--", "vitest", "--version"]),
        ("vitest", "bunx", "bunx", &["--no-install", "vitest", "--version"]),
        ("vitest", "bun", "bun", &["x", "--no-install", "vitest", "--version"]),
        ("vitest", "sh", "vitest", &["--version"]),
        ("node", "npx", "node", &["--version"]),
        ("node", "sh", "node", &["--version"]),
    ];
    for (tool, program, expected_program, expected_args) in rows {
        let base = Cmd { args: vec!["vitest".into(), "run".into()], ..Cmd::new(program) };
        let expected: (OsString, Vec<OsString>) =
            (expected_program.into(), expected_args.iter().map(Into::into).collect());
        assert_eq!(vitest_version_probe(tool, &base, &|_| None), expected, "{tool} via {program}");
    }
}
