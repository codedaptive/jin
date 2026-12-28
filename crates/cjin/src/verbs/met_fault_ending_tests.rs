use super::met_fault_ending::met_fault_ending;
use cjin_discovery::Refused;
use cjin_runner::{MetFault, RunFault};
use std::time::{Duration, Instant};

#[test]
fn met_fault_ending_names_the_earliest_fault_last() {
    let t = Instant::now();
    let a = |met| MetFault::new("python", "python --collect-only a", "not installed", "tool-missing", met);
    let b = MetFault::new("python", "python --collect-only b", "not installed", "tool-missing", t);
    let both = vec!["py:a".into(), "py:b".into()];
    let messages = vec![
        "py:a: python: python --collect-only a: not installed".into(),
        "py:b: python: python --collect-only b: not installed".into(),
    ];
    let mut failures = Vec::new();
    for (case, failed, whole, met_faults, expected) in [
        ("no met fault", vec!["py:a".into()], vec![], vec![], None),
        ("no failed root", vec![], vec![], vec![a(t)], None),
        (
            "b met first but added second", both.clone(), messages.clone(), vec![a(t + Duration::from_secs(1)), b.clone()],
            Some("4:named py:a\nnamed py:b\ntool fault: tool-missing; slower path: python installed, then the same command"),
        ),
        (
            "a added first at the same moment", both, messages, vec![a(t), b],
            Some("4:named py:b\nnamed py:a\ntool fault: tool-missing; slower path: python installed, then the same command"),
        ),
        (
            "cause not in listing", vec!["py:a".into()], vec!["py:a: incomplete pytest listing for a.".into()], vec![a(t)],
            Some("4:named py:a\npython: python --collect-only a: not installed\ntool fault: tool-missing; slower path: python installed, then the same command"),
        ),
    ] {
        let result = std::panic::catch_unwind(|| {
            let refused = Refused { failed, whole, met_faults, ..Default::default() };
            let actual = met_fault_ending(&refused, &|s| format!("named {s}"));
            assert_eq!(actual, expected.map(|text| RunFault::Failed(text.into())), "{case}");
        });
        if result.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
