// codechi:test zut
#[test]
fn push_prune_not_done_adds_one_line_per_call() {
    const DISK_FULL: &str = "prune not done: disk full; what it did not remove waits for the next prune";
    let mut failures = Vec::new();
    for (case, before, reasons, expected) in [
        ("empty", vec![], vec!["disk full"], vec![DISK_FULL]),
        ("unrelated", vec!["first", "second"], vec!["disk full"], vec!["first", "second", DISK_FULL]),
        ("same reason", vec![], vec!["disk full", "disk full"], vec![DISK_FULL]),
        ("another reason", vec![], vec!["disk full", "locked"], vec![DISK_FULL]),
    ] {
        let mut findings: Vec<String> = before.into_iter().map(String::from).collect();
        for reason in reasons {
            crate::push_prune_not_done(&mut findings, reason);
        }
        if findings != expected {
            failures.push(format!("{case}: got {findings:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
