// codechi:test zut
use super::forgettable;
use crate::{Observation, RecordTime};
use std::convert::Infallible;

#[test]
fn selects_errors_and_disputes() {
    for (case, outcomes, expected) in [
        ("error", vec!["error"], vec!["error"]),
        ("error and skip", vec!["error", "skipped"], vec!["error"]),
        ("pass", vec!["pass"], vec![]),
        ("fail", vec!["fail"], vec![]),
        ("pass and fail", vec!["pass", "fail"], vec!["pass", "fail"]),
        ("pass error and skip", vec!["pass", "error", "skipped"], vec!["pass", "error"]),
        ("legacy skip", vec!["legacy"], vec![]),
    ] {
        let records: Vec<_> = outcomes.iter().map(|outcome| Observation {
            time: RecordTime::At(1),
            id: (*outcome).into(),
            outcome: if *outcome == "legacy" { "error" } else { outcome }.to_string(),
            cjin: None,
            reason: None,
        }).collect();
        let kept: Vec<_> = records.iter().collect();
        let actual = forgettable("a", &kept, |record| Ok::<_, Infallible>(Some(
            if record.id == "legacy" { "the runner did not run exactly one test: 1 skipped" } else { "log" }.into(),
        ))).unwrap();
        assert_eq!(actual.iter().map(|record| record.id.as_str()).collect::<Vec<_>>(), expected, "{case}");
    }
}
