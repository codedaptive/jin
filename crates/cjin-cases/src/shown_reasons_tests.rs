// codechi:test zut
#[test]
fn shown_reasons_caps_at_ten() {
    let reasons: Vec<_> = (1..=12).map(|n| format!("r{n}")).collect();
    let mut failures = Vec::new();
    for (count, expected) in [
        (0, vec![]),
        (10, vec!["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10"]),
        (12, vec!["r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10", "and 2 more"]),
    ] {
        let actual = crate::shown_reasons(&reasons[..count]);
        if actual != expected {
            failures.push(format!("{count}: got {actual:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
