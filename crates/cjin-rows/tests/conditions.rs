// codechi:test zut
use cjin_rows::*;

#[test]
fn only_unseen_programs_and_tracer_advice_are_untraced_only() {
    assert_eq!(PROTECTED, " (Protected)");
    for (message, expected) in [
        ("p:t: the tracer could not see /usr/bin/time (Protected). Its reads are unknown. Use a traceable copy of the program.", true),
        ("p:t: the tracer could not see /bin/sh (Protected), /usr/bin/time (Protected). Its reads are unknown. Use a traceable copy of the program.", true),
        ("p:t: the tracer could not see /usr/bin/time (Protected). Its reads are unknown. Use a traceable copy of the program. Homebrew provides traceable copies through gnu-time.", true),
        ("a/data changed while it ran", false),
        ("a/data changed while p:t ran. Prove again when nothing is editing the tree.", false),
        ("p:t: the tracer could not see /bin/sh (Protected). Its reads are unknown. Use a traceable copy of the program. p:t left child processes running [12]. Stop and wait for every child before the test ends.", false),
        ("p:t: the tracer could not see /bin/sync (ReadLost). Its reads are unknown.", true),
        ("p:t: the tracer could not see /bin/sync (NotInjected). Its reads are unknown. A child did not announce its start. It may have been killed before the tracer loaded.", true),
        ("p:t: the tracer could not see /bin/sh (Protected), bin/sync (ReadLost). Its reads are unknown. Use a traceable copy of the program. Repeat the same command. If it recurs, report this tracer fault to Jin's creator.", true),
        ("p:t: the tracer could not see /bin/sh (Protected), bin/sync (NotInjected). Its reads are unknown. A child did not announce its start. It may have been killed before the tracer loaded. Use a traceable copy of the program.", true),
        ("p:t: the tracer could not see /usr/bin/time (Protected), /bin/sync (Other). Its reads are unknown. Use a traceable copy of the program. Homebrew provides traceable copies through gnu-time. Repeat the same command. If it recurs, report this tracer fault to Jin's creator.", true),
        ("p:t: the tracer could not see /bin/sync (ReadLost). Its reads are unknown. p:t: the scan failed. Repeat the same command. If it recurs, report this tracer fault to Jin's creator.", false),
        ("p:t: the tracer could not see /bin/sync (ReadLost). Its reads are unknown. p:u: the tracer could not see /bin/sh (Protected). Its reads are unknown.", false),
        ("p:t: the tracer could not see /bin/sync (ReadLost). Its reads are unknown. a/data changed while p:t ran. Prove again when nothing is editing the tree.", false),
        ("p:t: the tracer could not see /bin/sh (Protected). Its reads are unknown. Use a traceable copy of the program. p:t: the scan failed.", false),
        ("", false),
    ] {
        assert_eq!(untraced_only(message), expected, "{message:?}");
    }
}

/// These strings are persisted in registrations and compared across releases.
#[test]
fn stored_kinds_and_path_states_are_stable() {
    for (kind, label) in [(WT, "wt"), (STAT, "stat"), (LIST, "list"), (OUT, "out"), (PROGRAM, "program"), (ENV, "env"), (DECL, "decl"), (GROUP, "group")] {
        let row = Row::new(kind, String::from("a dir/x"), "raw+hash");
        assert_eq!((row.kind.as_str(), row.name.as_str(), row.hash.as_str()), (label, "a dir/x", "raw+hash"));
    }
    assert_eq!((ABSENT, DIRECTORY), ("-", "d"));
}

#[test]
fn hashes_the_git_blob_header_as_well_as_the_bytes() {
    assert_eq!(blob_id(b""), "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391");
    assert_eq!(blob_id(b"hello\n"), "ce013625030ba8dba906f756967f9e9ca394464a");
}

#[test]
fn keys_ignore_order_and_repeats_but_include_state() {
    let a = Row::new(WT, "a", "1");
    let b = Row::new(WT, "b", "2");
    let k = registration_key(&[a.clone(), b.clone()]);
    assert_eq!(k, registration_key(&[b.clone(), a.clone(), a.clone()]));
    assert_ne!(k, registration_key(&[a, Row::new(WT, "b", "3")]));
    assert_eq!(group_row("g", &[b.clone()]).kind, GROUP);
    assert_eq!(group_row("g", &[b.clone()]).hash, registration_key(&[b]));
}

#[test]
fn only_named_python_lookups_can_use_login_values() {
    let volatile = [
        "SSH_AUTH_SOCK", "TERM_SESSION_ID", "TERM_PROGRAM", "TERM_PROGRAM_VERSION", "__CF_USER_TEXT_ENCODING",
        "SECURITYSESSIONID", "LaunchInstanceID", "XPC_SERVICE_NAME", "SHLVL", "OLDPWD", "PWD", "_", "COLORTERM",
        "ITERM_PROFILE", "HERDR_PANE", "CODEX_THREAD_ID", "CLAUDE_SESSION_ID", "CLAUDE_CODE_SESSION_ID",
    ].map(String::from);
    let stable = ["MY_PWD", "TERM", "CLAUDE_MODEL", "SSH_HOST", "FEATURE"].map(String::from);
    let names = [volatile.as_slice(), &stable, &["TMPDIR".into()]].concat();
    assert_eq!(session::inherited(&names, false), stable);
    assert_eq!(session::inherited(&names, true), [&volatile[..], &stable].concat());
}

#[test]
fn lock_toolchain_compiler_platform_and_isolation_rows_are_settled() {
    for row in [
        Row::new(WT, "Cargo.lock", "x"),
        Row::new(WT, "sub/Cargo.lock", "x"),
        Row::new(WT, "pkg/Package.resolved", "x"),
        Row::new(WT, "rust-toolchain.toml", "x"),
        Row::new(STAT, "rust-toolchain", "f"),
        Row::new(ENV, "RUSTFLAGS", "-C x"),
        Row::new(ENV, "CARGO_PROFILE_TEST_OPT_LEVEL", "3"),
        Row::new(DECL, "platform", "macos-aarch64"),
        Row::new(DECL, "isolation:a.py", "case"),
        Row::new(DECL, "candidate:a.py", "file"),
        Row::new(DECL, "version:rustc -vV", "1"),
        Row::new(PROGRAM, "/usr/bin/true", "x"),
    ] {
        assert!(settled(&row), "{row:?}");
    }
    for row in [Row::new(WT, "src/lib.rs", "x"), Row::new(WT, "Cargo.toml", "x"), Row::new(ENV, "MODEL_DIR", "x"), Row::new(OUT, "/a", "x")] {
        assert!(!settled(&row), "{row:?}");
    }
}
