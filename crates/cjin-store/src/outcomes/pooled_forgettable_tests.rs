// codechi:test zut
use super::pooled_forgettable;
use crate::{DamagedRecord, Observation, RecordTime, Recorded, RunnerKinds};
use std::convert::Infallible;

#[test]
fn judges_the_readable_records_of_every_group_together() {
    let read = |id: &str, outcome: &str| Recorded::Read(Observation {
        time: RecordTime::At(1), id: id.into(), outcome: outcome.into(), cjin: None, reason: None, duration_ms: None,
    });
    let damaged = Recorded::Damaged(DamagedRecord {
        time: RecordTime::At(1), id: "damaged".into(), reason: "unknown outcome".into(),
    });
    for (case, groups, expected) in [
        (
            "pass and error in two groups",
            vec![(false, vec![read("a", "pass")]), (false, vec![read("b", "error")])],
            vec!["a", "b"],
        ),
        ("pass alone", vec![(false, vec![read("a", "pass")])], vec![]),
        (
            "error in a lost group beside a pass",
            vec![(true, vec![read("a", "error")]), (false, vec![read("b", "pass")])],
            vec![],
        ),
        ("damaged beside an error", vec![(false, vec![damaged, read("b", "error")])], vec!["b"]),
    ] {
        let Ok(actual) = pooled_forgettable(&RunnerKinds::new(), "a", &groups, |_| Ok::<_, Infallible>(Some("log".into())));
        assert_eq!(actual.iter().map(|record| record.id.as_str()).collect::<Vec<_>>(), expected, "{case}");
    }
}
