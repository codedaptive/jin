// codechi:test zut
use super::forgettable;
use crate::{Observation, RecordTime};
use std::convert::Infallible;

#[test]
fn ignored_output_is_forgotten_only_for_the_matching_test() {
    let record = Observation {
        time: RecordTime::At(1), id: "o".into(), outcome: "error".into(), cjin: None, reason: None,
    };
    for (name, expected) in [
        ("rs:pkg/test/target::other", vec![]),
        ("rs:pkg/test/target::m::t", vec!["o"]),
    ] {
        let actual = forgettable(name, &[&record], |_| Ok::<_, Infallible>(Some("test other ... ignored".into()))).unwrap();
        assert_eq!(actual.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), expected, "{name}");
    }
}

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
