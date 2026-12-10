use super::cannot_execute::cannot_execute;
use crate::cargo::BROKEN_PHRASES;
use crate::text::RunLog;
use receipts::{Outcome, Verdict};

/// The repository's programs in these cases: those named `./…` or `/repo/…`.
fn inside(program: &str) -> bool {
    program.starts_with("./") || program.starts_with("/repo/")
}

#[test]
fn cannot_execute_cases() {
    let cases = [
        ("shell bare", 127, "sh", "sh: sccache: command not found", Some((Verdict::NotAvailable, "sccache"))),
        (
            "shell absolute", 127, "sh", "sh: /opt/homebrew/bin/sccache: No such file or directory",
            Some((Verdict::NotAvailable, "/opt/homebrew/bin/sccache")),
        ),
        (
            "shell relative", 127, "sh", "sh: ./scripts/gone.sh: No such file or directory",
            Some((Verdict::Broken, "./scripts/gone.sh is in the repository but missing: \
                sh: ./scripts/gone.sh: No such file or directory")),
        ),
        (
            "shell unnamed", 127, "sh", "boom\n",
            Some((Verdict::Broken, "exit 127 with no line from the shell naming a program it could not find")),
        ),
        (
            "permission", 126, "/repo/x.sh", "sh: /repo/x.sh: Permission denied",
            Some((Verdict::Broken, "/repo/x.sh is in the repository but cannot be executed: \
                exit 126: sh: /repo/x.sh: Permission denied")),
        ),
        (
            "no detail", 126, "/repo/x.sh", "",
            Some((Verdict::Broken, "/repo/x.sh is in the repository but cannot be executed: exit 126")),
        ),
        (
            "outside permission", 126, "sh", "sh: /repo/x.sh: Permission denied",
            Some((Verdict::Broken, "exit 126: the program could not be executed: sh: /repo/x.sh: Permission denied")),
        ),
        (
            "outside no detail", 126, "sh", "",
            Some((Verdict::Broken, "exit 126: the program could not be executed")),
        ),
        // The reason names the wrapper that started, not the child named in its log.
        (
            "wrapper", 126, "/repo/tools/wrap.sh", "sh: /repo/tools/child.sh: Permission denied",
            Some((Verdict::Broken, "/repo/tools/wrap.sh is in the repository but cannot be executed: \
                exit 126: sh: /repo/tools/child.sh: Permission denied")),
        ),
        (
            "cargo outside", 101, "sh",
            "error: could not execute process `/opt/nowhere/sccache \
                /home/dev/.rustup/toolchains/stable-aarch64-apple-darwin/bin/rustc -vV` (never executed)\n\n\
                Caused by:\n  No such file or directory (os error 2)\n",
            Some((Verdict::NotAvailable, "/opt/nowhere/sccache")),
        ),
        (
            "cargo inside", 101, "sh",
            "error: could not execute process `/repo/tools/sccache rustc -vV` (never executed)\n\n\
                Caused by:\n  No such file or directory (os error 2)\n",
            Some((Verdict::Broken, "/repo/tools/sccache is in the repository but missing: \
                cargo could not execute /repo/tools/sccache: No such file or directory (os error 2)")),
        ),
        (
            "cargo permission", 101, "sh",
            "error: could not execute process `/tmp/p/notexec.sh \
                /home/dev/.rustup/toolchains/stable-aarch64-apple-darwin/bin/rustc -vV` (never executed)\n\n\
                Caused by:\n  Permission denied (os error 13)\n",
            Some((Verdict::Broken, "cargo could not execute /tmp/p/notexec.sh: Permission denied (os error 13)")),
        ),
        (
            "cargo inside no exec", 101, "sh",
            "error: could not execute process `/repo/tools/wrap.sh /x/rustc -vV` (never executed)\n\n\
                Caused by:\n  Permission denied (os error 13)\n",
            Some((Verdict::Broken, "/repo/tools/wrap.sh is in the repository but cannot be executed: \
                cargo could not execute /repo/tools/wrap.sh: Permission denied (os error 13)")),
        ),
        (
            "cargo inside exit 126", 101, "sh",
            "error: process didn't exit successfully: `/repo/tools/wrap.sh /x/rustc -vV` (exit status: 126)\n",
            Some((Verdict::Broken, "cargo could not execute /repo/tools/wrap.sh: exit status 126")),
        ),
        (
            "cargo format", 101, "sh",
            "error: process didn't exit successfully: `/tmp/p/elfjunk \
                /home/dev/.rustup/toolchains/stable-aarch64-apple-darwin/bin/rustc -vV` (exit status: 126)\n\
                --- stderr\n/tmp/p/elfjunk: /tmp/p/elfjunk: cannot execute binary file\n\n",
            Some((Verdict::Broken, "cargo could not execute /tmp/p/elfjunk: exit status 126")),
        ),
        (
            "compile", 101, "sh",
            "error[E0308]: mismatched types\n --> src/lib.rs:1:21\n...\n\
                error: could not compile `p` (lib) due to 1 previous error\n",
            None,
        ),
        ("other exit", 1, "sh", "sh: foo: command not found", None),
        ("success", 0, "sh", "", None),
        (
            "cargo exit 0", 0, "sh",
            "error: could not execute process `/opt/nowhere/sccache \
                /home/dev/.rustup/toolchains/stable-aarch64-apple-darwin/bin/rustc -vV` (never executed)\n\n\
                Caused by:\n  No such file or directory (os error 2)\n",
            None,
        ),
        (
            "not a shell", 127, "sh", "cat: x: No such file or directory",
            Some((Verdict::Broken, "exit 127 with no line from the shell naming a program it could not find")),
        ),
    ];
    let mut failures = Vec::new();
    for (label, code, program, text, expected) in cases {
        let actual = cannot_execute(code, &RunLog::text(text), program, &inside, &[], &[]);
        let expected = expected.map(|(verdict, reason)| Outcome {
            verdict,
            reason: reason.to_owned(),
            exit_code: Some(code),
        });
        if actual != expected {
            failures.push(format!("{label}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A case of `cannot_execute_after_a_broken_phrase`: label, exit code, program, log, the runner's phrases, the check's
/// `broken_when`, and the expected verdict and reason.
type PhraseCase<'a> = (&'a str, i32, &'a str, String, &'a [&'a str], &'a [String], Option<(Verdict, &'a str)>);

/// A run that printed a broken phrase (the runner's, the check's `broken_when` or a full-disk line) keeps its reader's
/// outcome whatever its exit: `None`. With no such phrase in the log, the exit still reads as before.
#[test]
fn cannot_execute_after_a_broken_phrase() {
    let not_found = "sh: 1: foo: not found\n";
    let cargo_missing = "error: could not execute process `/opt/nowhere/sccache \
        /home/dev/.rustup/toolchains/stable-aarch64-apple-darwin/bin/rustc -vV` (never executed)\n\n\
        Caused by:\n  No such file or directory (os error 2)\n";
    let registry = ["registry unreachable".to_owned()];
    let cases: [PhraseCase; 6] = [
        (
            "exit 127, full disk", 127, "foo",
            format!("{not_found}error: failed to write x: No space left on device (os error 28)\n"), &[], &[], None,
        ),
        (
            "exit 127, broken_when", 127, "foo", format!("{not_found}fetch: registry unreachable\n"), &[], &registry,
            None,
        ),
        (
            "exit 127, runner phrase", 127, "foo",
            format!("{not_found}error: failed to download from `https://static.crates.io/x`\n"), BROKEN_PHRASES, &[],
            None,
        ),
        (
            "exit 126 inside, full disk", 126, "./run.sh",
            "sh: ./run.sh: Permission denied\nNo space left on device\n".to_owned(), &[], &[], None,
        ),
        ("cargo, disk quota", 101, "sh", format!("{cargo_missing}Disk quota exceeded\n"), &[], &[], None),
        (
            "exit 127, no phrase printed", 127, "foo", not_found.to_owned(), BROKEN_PHRASES, &registry,
            Some((Verdict::NotAvailable, "foo")),
        ),
    ];
    let mut failures = Vec::new();
    for (label, code, program, text, phrases, broken_when, expected) in cases {
        let actual = cannot_execute(code, &RunLog::text(&text), program, &inside, phrases, broken_when);
        let expected = expected.map(|(verdict, reason)| Outcome {
            verdict,
            reason: reason.to_owned(),
            exit_code: Some(code),
        });
        if actual != expected {
            failures.push(format!("{label}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
