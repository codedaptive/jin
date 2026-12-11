use std::ffi::OsString;
use std::path::PathBuf;

use procio::Cmd;

use super::vitest_probe_form::vitest_probe_form;

/// A run's words, and the program and arguments of the form expected for it.
type Row = (&'static [&'static str], Option<(&'static str, &'static [&'static str])>);

/// The bin a Windows yarn probe finds in the rows that give one.
const FOUND: &str = "C:\\p\\node_modules\\.bin\\vitest.CMD";

#[test]
fn gives_the_form_that_asks_the_runs_own_vitest() {
    let rows: [Row; 14] = [
        (&["vitest", "run"], Some(("vitest", &["--version"]))),
        (&["./node_modules/.bin/vitest", "run"], Some(("./node_modules/.bin/vitest", &["--version"]))),
        (&["/usr/local/bin/npx", "vitest", "run"],
            Some(("/usr/local/bin/npx", &["--no-install", "vitest", "--version"]))),
        (&["C:\\x\\npx.cmd", "vitest", "run"], Some(("C:\\x\\npx.cmd", &["--no-install", "vitest", "--version"]))),
        (&["pnpm", "vitest", "run"], Some(("pnpm", &["exec", "vitest", "--version"]))),
        (&["yarn", "vitest", "run"], Some(("yarn", &["--silent", "exec", "--", "vitest", "--version"]))),
        (&["bunx", "vitest", "run"], Some(("bunx", &["--no-install", "vitest", "--version"]))),
        (&["bun", "x", "vitest", "run"], Some(("bun", &["x", "--no-install", "vitest", "--version"]))),
        (&["node", "node_modules/.bin/vitest", "run"], Some(("node", &["node_modules/.bin/vitest", "--version"]))),
        (&["node", "--experimental-vm-modules", "node_modules/.bin/vitest", "run"],
            Some(("node", &["node_modules/.bin/vitest", "--version"]))),
        (&["node", "-r", "./setup.cjs", "./node_modules/.bin/vitest", "run"],
            Some(("node", &["./node_modules/.bin/vitest", "--version"]))),
        (&["sh", "-c", "vitest run"], None),
        (&["make", "test"], None),
        (&["node", "scripts/test.js", "run"], None),
    ];
    // Windows or not, and the bin `yarn_vitest` gives, for each row; the rows above are not Windows and find none.
    let platform_rows: [(Row, bool, Option<&str>); 5] = [
        ((&["yarn", "vitest", "run"], Some((FOUND, &["--version"]))), true, Some(FOUND)),
        ((&["yarn", "vitest", "run"], None), true, None),
        ((&["C:\\x\\yarn.cmd", "vitest"], Some((FOUND, &["--version"]))), true, Some(FOUND)),
        ((&["npx", "vitest", "run"], Some(("npx", &["--no-install", "vitest", "--version"]))), true, Some(FOUND)),
        ((&["yarn", "vitest", "run"], Some(("yarn", &["--silent", "exec", "--", "vitest", "--version"]))), false,
            Some(FOUND)),
    ];
    let all = rows.into_iter().map(|row| (row, false, None)).chain(platform_rows);
    let mut failures = Vec::new();
    for ((words, expected), windows, found) in all {
        let base = Cmd { args: words[1..].iter().map(OsString::from).collect(), ..Cmd::new(words[0]) };
        let expected: Option<(OsString, Vec<OsString>)> =
            expected.map(|(program, args)| (program.into(), args.iter().map(Into::into).collect()));
        let form = vitest_probe_form(&base, windows, &|| found.map(PathBuf::from));
        if form != expected {
            failures.push(format!("{words:?} (windows {windows}): {form:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
