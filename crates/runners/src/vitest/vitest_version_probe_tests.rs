use std::ffi::OsString;

use procio::Cmd;

use super::vitest_version_probe::vitest_version_probe;

#[test]
fn vitest_is_asked_through_the_program_the_run_starts() {
    let rows: [(&str, &[&str], &str, &[&str]); 14] = [
        ("vitest", &["vitest", "run"], "vitest", &["--version"]),
        ("vitest", &["./node_modules/.bin/vitest", "run"], "./node_modules/.bin/vitest", &["--version"]),
        ("vitest", &["/usr/local/bin/npx", "vitest", "run"], "/usr/local/bin/npx",
            &["--no-install", "vitest", "--version"]),
        ("vitest", &["C:\\x\\npx.cmd", "vitest", "run"], "C:\\x\\npx.cmd", &["--no-install", "vitest", "--version"]),
        ("vitest", &["pnpm", "vitest", "run"], "pnpm", &["exec", "vitest", "--version"]),
        ("vitest", &["yarn", "vitest", "run"], "yarn", &["--silent", "exec", "--", "vitest", "--version"]),
        ("vitest", &["bunx", "vitest", "run"], "bunx", &["--no-install", "vitest", "--version"]),
        ("vitest", &["bun", "x", "vitest", "run"], "bun", &["x", "--no-install", "vitest", "--version"]),
        ("vitest", &["node", "node_modules/.bin/vitest", "run"], "node", &["node_modules/.bin/vitest", "--version"]),
        ("vitest", &["node", "--experimental-vm-modules", "node_modules/.bin/vitest", "run"], "node",
            &["node_modules/.bin/vitest", "--version"]),
        ("vitest", &["node", "-r", "./setup.cjs", "./node_modules/.bin/vitest", "run"], "node",
            &["./node_modules/.bin/vitest", "--version"]),
        ("vitest", &["sh", "-c", "vitest run"], "sh", &["--version"]),
        ("node", &["npx", "vitest", "run"], "node", &["--version"]),
        ("node", &["sh", "-c", "vitest run"], "node", &["--version"]),
    ];
    let mut failures = Vec::new();
    for (tool, words, expected_program, expected_args) in rows {
        let base = Cmd { args: words[1..].iter().map(OsString::from).collect(), ..Cmd::new(words[0]) };
        let expected: (OsString, Vec<OsString>) =
            (expected_program.into(), expected_args.iter().map(Into::into).collect());
        let probe = vitest_version_probe(tool, &base, &|_| None);
        if probe != expected {
            failures.push(format!("{tool} via {words:?}: {probe:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
