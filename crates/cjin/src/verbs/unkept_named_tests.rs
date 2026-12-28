use super::unkept_named;
use cjin_discovery::Refused;
use cjin_runner::MetFault;
use std::time::{Duration, Instant};

#[test]
fn unkept_named_lists_unique_lines_in_order() {
    let t = Instant::now();
    let later = t + Duration::from_secs(1);
    let a = |at| MetFault::new("python", "python --collect-only a", "not installed", "tool-missing", at);
    let b = |at| MetFault::new("pytest", "pytest --collect-only b", "timed out", "tool-failed", at);
    let mut failures = Vec::new();
    for (case, refused, expected) in [
        ("one root", Refused {
            unkept: vec![("py:a".into(), "py:a: changed".into(), vec![])],
            ..Default::default()
        }, vec!["py:a: changed"]),
        ("push order", Refused {
            unkept: vec![("py:b".into(), "py:b: changed".into(), vec![]), ("py:a".into(), "py:a: changed".into(), vec![])],
            ..Default::default()
        }, vec!["py:b: changed", "py:a: changed"]),
        ("duplicate root line", Refused {
            unkept: vec![("py:a".into(), "py:a: changed".into(), vec![]), ("py:a".into(), "py:a: changed".into(), vec![])],
            ..Default::default()
        }, vec!["py:a: changed"]),
        ("root and went around", Refused {
            unkept: vec![("py:a".into(), "py:a: changed".into(), vec![])],
            went_around: vec![a(t)],
            ..Default::default()
        }, vec!["py:a: changed", "python: python --collect-only a: not installed", "tool fault: tool-missing; slower path: python installed, then the same command"]),
        ("fault moments", Refused {
            went_around: vec![b(later), a(t)],
            ..Default::default()
        }, vec!["python: python --collect-only a: not installed", "tool fault: tool-missing; slower path: python installed, then the same command", "pytest: pytest --collect-only b: timed out", "tool fault: tool-failed; slower path: pytest --collect-only b run by hand until it answers, then the same command"]),
        ("duplicate fault lines", Refused {
            unkept: vec![("py:a".into(), "python: python --collect-only a: not installed".into(), vec![])],
            went_around: vec![a(later), a(t)],
            ..Default::default()
        }, vec!["python: python --collect-only a: not installed", "tool fault: tool-missing; slower path: python installed, then the same command"]),
        ("other fields ignored", Refused {
            failed: vec!["py:a".into()],
            met_faults: vec![a(t)],
            ..Default::default()
        }, vec![]),
    ] {
        let result = std::panic::catch_unwind(|| {
            assert_eq!(unkept_named(&refused), expected, "{case}");
        });
        if result.is_err() { failures.push(case); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
