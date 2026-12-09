use super::cannot_execute::cannot_execute;
use crate::text::RunLog;
use receipts::{Outcome, Verdict};

#[test]
fn cannot_execute_cases() {
    let cases = [
        ("shell bare", 127, "sh: sccache: command not found", Some((Verdict::NotAvailable, "sccache"))),
        ("shell absolute", 127, "sh: /opt/homebrew/bin/sccache: No such file or directory", Some((Verdict::NotAvailable, "/opt/homebrew/bin/sccache"))),
        ("shell relative", 127, "sh: ./scripts/gone.sh: No such file or directory", Some((Verdict::Broken, "./scripts/gone.sh is in the repository but missing: sh: ./scripts/gone.sh: No such file or directory"))),
        ("shell unnamed", 127, "boom\n", Some((Verdict::Broken, "exit 127 with no line from the shell naming a program it could not find"))),
        ("permission", 126, "sh: /repo/x.sh: Permission denied", Some((Verdict::Broken, "exit 126: the program could not be executed: sh: /repo/x.sh: Permission denied"))),
        ("no detail", 126, "", Some((Verdict::Broken, "exit 126: the program could not be executed"))),
        ("cargo outside", 101, "error: could not execute process `/opt/nowhere/sccache /Users/bob/.rustup/toolchains/stable-aarch64-apple-darwin/bin/rustc -vV` (never executed)\n\nCaused by:\n  No such file or directory (os error 2)\n", Some((Verdict::NotAvailable, "/opt/nowhere/sccache"))),
        ("cargo inside", 101, "error: could not execute process `/repo/tools/sccache rustc -vV` (never executed)\n\nCaused by:\n  No such file or directory (os error 2)\n", Some((Verdict::Broken, "/repo/tools/sccache is in the repository but missing: cargo could not execute /repo/tools/sccache: No such file or directory (os error 2)"))),
        ("cargo permission", 101, "error: could not execute process `/tmp/p/notexec.sh /Users/bob/.rustup/toolchains/stable-aarch64-apple-darwin/bin/rustc -vV` (never executed)\n\nCaused by:\n  Permission denied (os error 13)\n", Some((Verdict::Broken, "cargo could not execute /tmp/p/notexec.sh: Permission denied (os error 13)"))),
        ("cargo inside no exec", 101, "error: could not execute process `/repo/tools/wrap.sh /x/rustc -vV` (never executed)\n\nCaused by:\n  Permission denied (os error 13)\n", Some((Verdict::Broken, "/repo/tools/wrap.sh is in the repository but lacks its exec bit: cargo could not execute /repo/tools/wrap.sh: Permission denied (os error 13)"))),
        ("cargo inside exit 126", 101, "error: process didn't exit successfully: `/repo/tools/wrap.sh /x/rustc -vV` (exit status: 126)\n", Some((Verdict::Broken, "cargo could not execute /repo/tools/wrap.sh: exit status 126"))),
        ("cargo format", 101, "error: process didn't exit successfully: `/tmp/p/elfjunk /Users/bob/.rustup/toolchains/stable-aarch64-apple-darwin/bin/rustc -vV` (exit status: 126)\n--- stderr\n/tmp/p/elfjunk: /tmp/p/elfjunk: cannot execute binary file\n\n", Some((Verdict::Broken, "cargo could not execute /tmp/p/elfjunk: exit status 126"))),
        ("compile", 101, "error[E0308]: mismatched types\n --> src/lib.rs:1:21\n...\nerror: could not compile `p` (lib) due to 1 previous error\n", None),
        ("other exit", 1, "sh: foo: command not found", None),
        ("success", 0, "", None),
        ("cargo exit 0", 0, "error: could not execute process `/opt/nowhere/sccache /Users/bob/.rustup/toolchains/stable-aarch64-apple-darwin/bin/rustc -vV` (never executed)\n\nCaused by:\n  No such file or directory (os error 2)\n", None),
        ("not a shell", 127, "cat: x: No such file or directory", Some((Verdict::Broken, "exit 127 with no line from the shell naming a program it could not find"))),
    ];
    let mut failures = Vec::new();
    for (label, code, text, expected) in cases {
        let actual = cannot_execute(code, &RunLog::text(text), &|p| p.starts_with("./") || p.starts_with("/repo/"));
        let expected = expected.map(|(verdict, reason)| Outcome { verdict, reason: reason.to_owned(), exit_code: Some(code) });
        if actual != expected { failures.push(format!("{label}: expected {expected:?}, got {actual:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
