use super::met_fault_ending::met_fault_ending;
use cjin_discovery::Refused;
use cjin_runner::{MetFault, RunFault};
use std::time::{Duration, Instant};

#[test]
fn met_fault_ending_names_the_earliest_fault_last() {
    let t = Instant::now();
    let later = t + Duration::from_secs(1);
    let a = |met| MetFault::new("python", "python --collect-only a", "not installed", "tool-missing", met);
    let b = |met| MetFault::new("python", "python --collect-only b", "not installed", "tool-missing", met);
    let c = |met| MetFault::new("python", "python --collect-only c", "not installed", "tool-missing", met);
    let both = vec!["py:a".into(), "py:b".into()];
    let three = vec!["py:a".into(), "py:b".into(), "py:c".into()];
    let missing_a = "py:a: python: python --collect-only a: not installed";
    let missing_b = "py:b: python: python --collect-only b: not installed";
    let missing_c = "py:c: python: python --collect-only c: not installed";
    let incomplete = "py:a: incomplete pytest listing for a.";
    let messages = vec![missing_a.into(), missing_b.into()];
    let mixed = vec!["py:t".into(), "py:b".into()];
    let faulted_t = vec![("py:t".into(), "no temp\ntool fault: no-temp-folder; slower path: x".into())];
    let mut failures = Vec::new();
    for (case, failed, whole, met_faults, faulted, temp_met, expected) in [
        ("no met fault", vec!["py:a".into()], vec![], vec![], vec![], None, None),
        ("no failed root", vec![], vec![], vec![a(t)], vec![], None, None),
        (
            "b met first but added second", both.clone(), messages.clone(), vec![a(later), b(t)], vec![], None,
            Some("4:named py:a\nnamed py:b\ntool fault: tool-missing; slower path: python installed, then the same command"),
        ),
        (
            "a added first at the same moment", both, messages, vec![a(t), b(t)], vec![], None,
            Some("4:named py:b\nnamed py:a\ntool fault: tool-missing; slower path: python installed, then the same command"),
        ),
        (
            "cause not in listing", vec!["py:a".into()], vec![incomplete.into()], vec![a(t)], vec![], None,
            Some("4:named py:a\npython: python --collect-only a: not installed\ntool fault: tool-missing; slower path: python installed, then the same command"),
        ),
        (
            "other roots in moment order", three.clone(), vec![missing_a.into(), missing_b.into(), missing_c.into()],
            vec![a(t + Duration::from_secs(2)), b(t), c(later)], vec![], None,
            Some("4:named py:c\nnamed py:a\nnamed py:b\ntool fault: tool-missing; slower path: python installed, then the same command"),
        ),
        (
            "untimed root follows timed roots", three, vec![incomplete.into(), missing_b.into(), missing_c.into()],
            vec![b(later), c(t)], vec![], None,
            Some("4:named py:b\nnamed py:a\nnamed py:c\ntool fault: tool-missing; slower path: python installed, then the same command"),
        ),
        (
            "tool missing before no temp", mixed.clone(), vec![missing_b.into()], vec![b(t)], faulted_t.clone(), Some(later),
            Some("4:named py:t\nnamed py:b\ntool fault: tool-missing; slower path: python installed, then the same command"),
        ),
        (
            "no temp before tool missing", mixed, vec![missing_b.into()], vec![b(later)], faulted_t, Some(t),
            Some("4:named py:b\nnamed py:t"),
        ),
    ] {
        let result = std::panic::catch_unwind(|| {
            let refused = Refused { failed, whole, met_faults, faulted, temp_met, ..Default::default() };
            let actual = met_fault_ending(&refused, &|s| format!("named {s}"));
            assert_eq!(actual, expected.map(|text| RunFault::Failed(text.into())), "{case}");
        });
        if result.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
