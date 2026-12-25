// codechi:test zut
#[test]
fn prune_not_done_quotes_the_reason() {
    let mut failures = Vec::new();
    for (reason, expected) in [
        ("disk full", "prune not done: disk full; what it did not remove waits for the next prune"),
        (
            "cannot remove /tmp/a b: Permission denied (os error 13)",
            "prune not done: cannot remove /tmp/a b: Permission denied (os error 13); what it did not remove waits for the next prune",
        ),
    ] {
        let actual = crate::prune_not_done(reason);
        if actual != expected {
            failures.push(format!("{reason}: got {actual:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
