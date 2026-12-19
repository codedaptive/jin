// codechi:test zut
#[test]
fn carried_env_preserves_caller_names_except_pytest_lookups() {
    let cases: &[(&str, bool, &[&str], &[&str])] = &[
        (
            "non-pytest keeps all names in order",
            false,
            &["FEATURE", "SSH_AUTH_SOCK", "TERM_PROGRAM_VERSION", "TMPDIR"],
            &["FEATURE", "SSH_AUTH_SOCK", "TERM_PROGRAM_VERSION", "TMPDIR"],
        ),
        (
            "pytest excludes lookup names",
            true,
            &["FEATURE", "SSH_AUTH_SOCK", "TMPDIR", "TERM_PROGRAM"],
            &["FEATURE", "TMPDIR"],
        ),
        ("empty non-pytest", false, &[], &[]),
        ("empty pytest", true, &[], &[]),
    ];
    let mut failures = Vec::new();
    for &(name, pytest, input, expected) in cases {
        let names: Vec<String> = input.iter().map(|name| (*name).to_owned()).collect();
        let actual: Vec<&str> = crate::carried_env(&names, pytest).collect();
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
