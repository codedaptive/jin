// codechi:test zut
use super::{FaultMet, FaultsMet};
use std::time::Duration;

fn fault(tool: &'static str, reason: &str, seconds: u64) -> FaultMet {
    FaultMet { tool, reason: reason.into(), met: Duration::from_secs(seconds) }
}

#[test]
fn one_entry_per_tool_and_reason_with_the_earliest_meeting() {
    let mut failures = Vec::new();
    for (case, met, expected) in [
        ("none", vec![], vec![]),
        (
            "a later repeat keeps the first moment",
            vec![fault("ccjin", "git", 3), fault("ccjin", "git", 9)],
            vec![fault("ccjin", "git", 3)],
        ),
        (
            "an earlier repeat moves the moment, not the place",
            vec![fault("ccjin", "git", 9), fault("ccjin", "usage", 5), fault("ccjin", "git", 3)],
            vec![fault("ccjin", "git", 3), fault("ccjin", "usage", 5)],
        ),
        (
            "another tool is another entry",
            vec![
                fault("ccjin", "untraced", 1),
                fault("ccting", "untraced", 2),
                fault("ccjin", "untraced", 3),
                fault("ccjin", "untraced", 4),
            ],
            vec![
                fault("ccjin", "untraced", 1),
                fault("ccting", "untraced", 2),
            ],
        ),
    ] {
        let checked = std::panic::catch_unwind(|| {
            let faults = FaultsMet::new();
            for fault in met {
                faults.meet(fault);
            }
            assert_eq!(faults.take(), expected, "{case}");
            assert!(faults.take().is_empty(), "{case}: taken twice");
        });
        if checked.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
