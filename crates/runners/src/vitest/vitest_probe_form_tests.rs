use std::ffi::OsString;

use procio::Cmd;

use super::vitest_probe_form::vitest_probe_form;

/// A run's words, and the program and arguments of the form expected for it.
type Row = (&'static [&'static str], Option<(&'static str, &'static [&'static str])>);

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
    let mut failures = Vec::new();
    for (words, expected) in rows {
        let base = Cmd { args: words[1..].iter().map(OsString::from).collect(), ..Cmd::new(words[0]) };
        let expected: Option<(OsString, Vec<OsString>)> =
            expected.map(|(program, args)| (program.into(), args.iter().map(Into::into).collect()));
        let form = vitest_probe_form(&base);
        if form != expected {
            failures.push(format!("{words:?}: {form:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
