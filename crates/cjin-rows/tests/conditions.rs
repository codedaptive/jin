use cjin_rows::*;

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
