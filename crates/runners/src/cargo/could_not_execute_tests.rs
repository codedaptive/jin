use super::could_not_execute::could_not_execute;
use crate::text::RunLog;

#[test]
fn could_not_execute_cases() {
    let cases = [
        (
            "missing absolute",
            "error: could not execute process `/opt/nowhere/sccache /Users/bob/.rustup/toolchains/\
             stable-aarch64-apple-darwin/bin/rustc -vV` (never executed)\
             \n\nCaused by:\n  No such file or directory (os error 2)\n",
            Some((
                "/opt/nowhere/sccache",
                "cargo could not execute /opt/nowhere/sccache: No such file or directory (os error 2)",
                Some(2),
            )),
        ),
        (
            "missing bare",
            "error: could not execute process `nosuchsccache /Users/bob/.rustup/toolchains/\
             stable-aarch64-apple-darwin/bin/rustc -vV` (never executed)\
             \n\nCaused by:\n  No such file or directory (os error 2)\n",
            Some((
                "nosuchsccache",
                "cargo could not execute nosuchsccache: No such file or directory (os error 2)",
                Some(2),
            )),
        ),
        (
            "permission",
            "error: could not execute process `/tmp/p/notexec.sh /Users/bob/.rustup/toolchains/\
             stable-aarch64-apple-darwin/bin/rustc -vV` (never executed)\
             \n\nCaused by:\n  Permission denied (os error 13)\n",
            Some((
                "/tmp/p/notexec.sh",
                "cargo could not execute /tmp/p/notexec.sh: Permission denied (os error 13)",
                Some(13),
            )),
        ),
        (
            "test runner",
            "    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.22s\
             \n     Running unittests src/lib.rs (target/debug/deps/p-f24)\
             \nerror: test failed, to rerun pass `--lib`\
             \n\nCaused by:\
             \n  could not execute process `/tmp/p/notexec.sh /tmp/p/target/debug/deps/p-f24` (never executed)\
             \n\nCaused by:\n  Permission denied (os error 13)\n",
            Some((
                "/tmp/p/notexec.sh",
                "cargo could not execute /tmp/p/notexec.sh: Permission denied (os error 13)",
                Some(13),
            )),
        ),
        (
            "format",
            "error: process didn't exit successfully: `/tmp/p/elfjunk /Users/bob/.rustup/toolchains/\
             stable-aarch64-apple-darwin/bin/rustc -vV` (exit status: 126)\
             \n--- stderr\n/tmp/p/elfjunk: /tmp/p/elfjunk: cannot execute binary file\n\n",
            Some(("/tmp/p/elfjunk", "cargo could not execute /tmp/p/elfjunk: exit status 126", None)),
        ),
        (
            "no cause",
            "\x1b[31merror: could not execute process `foo bar` (never executed)\x1b[0m\n",
            Some(("foo", "cargo could not execute foo", None)),
        ),
        (
            "indented 126",
            "  process didn't exit successfully: `foo bar` (exit status: 126)\n",
            Some(("foo", "cargo could not execute foo: exit status 126", None)),
        ),
        (
            "compile error",
            "error[E0308]: mismatched types\n --> src/lib.rs:1:21\n...\
             \nerror: could not compile `p` (lib) due to 1 previous error\n",
            None,
        ),
        ("mid line", "thread 't' panicked: could not execute process `x` (never executed)", None),
        ("status 101", "error: process didn't exit successfully: `target/debug/deps/p-1` (exit status: 101)", None),
    ];
    let mut failures = Vec::new();
    for (label, text, expected) in cases {
        let actual = could_not_execute(&RunLog::text(text));
        let expected = expected.map(|(program, reason, os_error)| (program.to_owned(), reason.to_owned(), os_error));
        if actual != expected { failures.push(format!("{label}: expected {expected:?}, got {actual:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
