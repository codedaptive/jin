use std::ffi::OsString;

use procio::Cmd;

use super::go_version_probe::go_version_probe;

fn cmd(words: &[&str]) -> Cmd {
    Cmd {
        program: words[0].into(),
        args: words[1..].iter().map(Into::into).collect(),
        cwd: None,
        env: Vec::new(),
        env_remove: Vec::new(),
        stdin: Vec::new(),
        timeout: None,
    }
}

/// (tool, the run's words, (program, args) expected).
type Row<'a> = (&'a str, &'a [&'a str], (&'a str, &'a [&'a str]));

#[test]
fn go_version_probe_asks_go_version_of_the_go_the_run_starts() {
    let rows: [Row<'_>; 4] = [
        ("go", &["/opt/homebrew/bin/go", "test", "./..."], ("/opt/homebrew/bin/go", &["version"])),
        ("go", &["C:\\go\\bin\\go.exe", "test", "./..."], ("C:\\go\\bin\\go.exe", &["version"])),
        ("go", &["sh", "-c", "go test ./..."], ("go", &["version"])),
        ("gofmt", &["go", "test", "./..."], ("gofmt", &["--version"])),
    ];
    for (tool, run, (program, args)) in rows {
        let expected: Option<(OsString, Vec<OsString>)> =
            Some((program.into(), args.iter().map(Into::into).collect()));
        assert_eq!(go_version_probe(tool, &cmd(run), &|_| None), expected, "{tool} {run:?}");
    }
}
