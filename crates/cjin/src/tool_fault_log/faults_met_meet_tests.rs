// codechi:test zut
use super::{FaultMet, FaultsMet};
use std::time::Duration;

fn fault(tool: &'static str, reason: &str, subject: Option<&str>, seconds: u64) -> FaultMet {
    FaultMet { tool, reason: reason.into(), subject: subject.map(Into::into), met: Duration::from_secs(seconds) }
}

#[test]
fn one_entry_per_tool_reason_and_subject_at_the_earliest_moment() {
    for (case, met, expected) in [
        ("none", vec![], vec![]),
        (
            "a later repeat keeps the first moment",
            vec![fault("ccjin", "git", None, 3), fault("ccjin", "git", None, 9)],
            vec![fault("ccjin", "git", None, 3)],
        ),
        (
            "an earlier repeat moves the moment, not the place",
            vec![fault("ccjin", "git", None, 9), fault("ccjin", "usage", None, 5), fault("ccjin", "git", None, 3)],
            vec![fault("ccjin", "git", None, 3), fault("ccjin", "usage", None, 5)],
        ),
        (
            "another tool or subject is another entry",
            vec![
                fault("ccjin", "untraced", None, 1),
                fault("ccting", "untraced", None, 2),
                fault("ccjin", "untraced", Some("ps"), 3),
                fault("ccjin", "untraced", Some("top"), 4),
            ],
            vec![
                fault("ccjin", "untraced", None, 1),
                fault("ccting", "untraced", None, 2),
                fault("ccjin", "untraced", Some("ps"), 3),
                fault("ccjin", "untraced", Some("top"), 4),
            ],
        ),
    ] {
        let faults = FaultsMet::new();
        for fault in met {
            faults.meet(fault);
        }
        assert_eq!(faults.take(), expected, "{case}");
        assert!(faults.take().is_empty(), "{case}: taken twice");
    }
}
