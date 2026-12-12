use super::broken_line::broken_line;
use super::reader::Reader;
use crate::text::RunLog;

/// A row: label, reader, the check's `broken_when`, the log, the line wanted.
type Row = (&'static str, Reader, &'static [&'static str], &'static str, Option<&'static str>);

#[test]
fn broken_line_rows() {
    let rows: [Row; 8] = [
        (
            "full disk, command", Reader::Command, &[], "building\n  write /tmp/x: No space left on device  \n",
            Some("write /tmp/x: No space left on device"),
        ),
        (
            "full disk, go", Reader::Go, &[], "=== RUN   TestA\n\twrite /tmp/x: No space left on device\n",
            Some("write /tmp/x: No space left on device"),
        ),
        (
            "full disk, go json", Reader::Go, &[],
            "{\"Action\":\"output\",\"Package\":\"example.com/m\",\
             \"Output\":\"    write /tmp/x: No space left on device\\n\"}\n",
            Some("write /tmp/x: No space left on device"),
        ),
        (
            "broken_when", Reader::Command, &["registry unreachable"], "ok\n fetch: Registry Unreachable \nexit\n",
            Some("fetch: Registry Unreachable"),
        ),
        (
            "go module the code lacks", Reader::Go, &[],
            "main.go:3:8: cannot find module providing package example.com/missing: module example.com/missing: \
             reading https://proxy.golang.org/example.com/missing/@v/list: 404 Not Found\n",
            None,
        ),
        (
            "go phrase", Reader::Go, &[],
            "t_test.go:4:2: cannot find module providing package example.com/dep: \
             module lookup disabled by GOPROXY=off\n",
            Some("t_test.go:4:2: cannot find module providing package example.com/dep: \
                  module lookup disabled by GOPROXY=off"),
        ),
        (
            "cargo phrase", Reader::Cargo, &[], "error: failed to download from `https://static.crates.io/x`\n",
            Some("error: failed to download from `https://static.crates.io/x`"),
        ),
        ("no line", Reader::Go, &["registry unreachable"], "--- FAIL: TestA (0.00s)\nFAIL\n", None),
    ];
    let mut failures = Vec::new();
    for (label, reader, broken_when, text, want) in rows {
        let broken_when: Vec<String> = broken_when.iter().map(|phrase| phrase.to_string()).collect();
        let got = broken_line(reader, &broken_when, &RunLog::text(text));
        if got.as_deref() != want {
            failures.push(format!("{label}: expected {want:?}, got {got:?}"));
        }
    }
    assert_eq!(failures, Vec::<String>::new());
}
