use super::shell_not_found::shell_not_found;
use crate::text::RunLog;

#[test]
fn shell_not_found_cases() {
    let cases = [
        ("sh", "sh: nosuchprog: command not found", Some(("sh: nosuchprog: command not found", "nosuchprog"))),
        (
            "absolute",
            "sh: /opt/nowhere/sccache: No such file or directory",
            Some(("sh: /opt/nowhere/sccache: No such file or directory", "/opt/nowhere/sccache")),
        ),
        (
            "relative",
            "sh: ./tools/run.sh: No such file or directory",
            Some(("sh: ./tools/run.sh: No such file or directory", "./tools/run.sh")),
        ),
        ("bash", "bash: nosuchprog: command not found", Some(("bash: nosuchprog: command not found", "nosuchprog"))),
        (
            "env",
            "env: nosuchprog: No such file or directory",
            Some(("env: nosuchprog: No such file or directory", "nosuchprog")),
        ),
        ("line number", "sh: 1: foo: not found", Some(("sh: 1: foo: not found", "foo"))),
        ("zsh", "zsh: command not found: foo", Some(("zsh: command not found: foo", "foo"))),
        (
            "script",
            "/x/badformat: line 1: not: command not found",
            Some(("/x/badformat: line 1: not: command not found", "not")),
        ),
        ("quoted", "env: 'foo': No such file or directory", Some(("env: 'foo': No such file or directory", "foo"))),
        ("backtick", "sh: `foo`: command not found", Some(("sh: `foo`: command not found", "foo"))),
        (
            "last and colour",
            "sh: first: not found\n\x1b[31msh: last: not found\x1b[0m  \nnoise\n",
            Some(("sh: last: not found", "last")),
        ),
        (
            "bash path",
            "/bin/bash: ./tools/x: No such file or directory",
            Some(("/bin/bash: ./tools/x: No such file or directory", "./tools/x")),
        ),
        (
            "bash script",
            "./run.sh: line 3: ./tools/x: No such file or directory",
            Some(("./run.sh: line 3: ./tools/x: No such file or directory", "./tools/x")),
        ),
        ("not a shell", "cat: x: No such file or directory", None),
        ("no line", "ordinary output\n", None),
        ("generic", "error: could not find foo", None),
        ("cargo cause", "  No such file or directory (os error 2)", None),
    ];
    let mut failures = Vec::new();
    for (label, text, expected) in cases {
        let actual = shell_not_found(&RunLog::text(text));
        let expected = expected.map(|(line, program)| (line.to_owned(), program.to_owned()));
        if actual != expected { failures.push(format!("{label}: expected {expected:?}, got {actual:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
