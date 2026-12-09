use std::ffi::OsString;

use procio::Cmd;

use super::vitest_version_probe::vitest_version_probe;

/// The tool asked, the run's words, the expected probe program and arguments (None: not asked).
type Row<'a> = (&'a str, &'a [&'a str], Option<(&'a str, &'a [&'a str])>);

#[test]
fn vitest_is_asked_in_its_form_and_any_other_tool_by_name() {
    let rows: [Row<'_>; 4] = [
        ("vitest", &["npx", "vitest", "run"], Some(("npx", &["--no-install", "vitest", "--version"]))),
        ("node", &["npx", "vitest", "run"], Some(("node", &["--version"]))),
        ("node", &["sh", "-c", "vitest run"], Some(("node", &["--version"]))),
        ("vitest", &["sh", "-c", "vitest run"], None),
    ];
    let mut failures = Vec::new();
    for (tool, words, expected) in rows {
        let base = Cmd { args: words[1..].iter().map(OsString::from).collect(), ..Cmd::new(words[0]) };
        let expected: Option<(OsString, Vec<OsString>)> =
            expected.map(|(program, args)| (program.into(), args.iter().map(Into::into).collect()));
        let probe = vitest_version_probe(tool, &base, &|_| None);
        if probe != expected {
            failures.push(format!("{tool} via {words:?}: {probe:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
