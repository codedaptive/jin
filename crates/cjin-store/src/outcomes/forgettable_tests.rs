// codechi:test zut
use super::forgettable;
use crate::{Observation, RecordTime, RunnerKinds};
use std::convert::Infallible;

#[test]
fn judges_legacy_skips_by_declared_kind() {
    let empty = RunnerKinds::new();
    let swift = RunnerKinds::from([("sw".into(), "swift".into())]);
    let skipped = "the test was skipped when run, so it proves nothing";
    let ignored = "test other ... ignored";
    for (kinds, name, outcome, output, expected) in [
        (&empty, "rs:pkg/test/target::other", "skipped", ignored, vec![]),
        (&empty, "rs:pkg/test/target::other", "error", ignored, vec!["o"]),
        (&empty, "rs:pkg/test/target::m::t", "error", ignored, vec!["o"]),
        (&empty, "sw:a", "error", skipped, vec!["o"]),
        (&swift, "sw:a", "error", skipped, vec![]),
    ] {
        let record = Observation {
            time: RecordTime::At(1), id: "o".into(), outcome: outcome.into(), cjin: None, reason: None, duration_ms: None,
        };
        let actual = forgettable(kinds, name, &[&record], |_| Ok::<_, Infallible>(Some(output.into()))).unwrap();
        assert_eq!(actual.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), expected, "{name} {kinds:?}");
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
            duration_ms: None,
        }).collect();
        let kept: Vec<_> = records.iter().collect();
        let actual = forgettable(&RunnerKinds::new(), "a", &kept, |record| Ok::<_, Infallible>(Some(
            if record.id == "legacy" { "the runner did not run exactly one test: 1 skipped" } else { "log" }.into(),
        ))).unwrap();
        assert_eq!(actual.iter().map(|record| record.id.as_str()).collect::<Vec<_>>(), expected, "{case}");
    }
}
