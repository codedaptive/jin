// codechi:test zut
use super::newest_skip;
use crate::{Observation, RecordTime};

#[test]
fn picks_the_newest_skip_breaking_ties_by_id() {
    let row = |id: &str, time| Observation {
        id: id.into(), outcome: "skipped".into(), cjin: None, time: RecordTime::At(time), reason: None, duration_ms: None,
    };
    let older = row("older", 1);
    let newer = row("newer", 2);
    let a = row("a", 3);
    let z = row("z", 3);
    for (case, skips, expected) in [
        ("empty", vec![], None),
        ("one skip", vec![&older], Some("older")),
        ("newest time", vec![&newer, &older], Some("newer")),
        ("tie a then z", vec![&a, &z], Some("a")),
        ("tie z then a", vec![&z, &a], Some("a")),
    ] {
        assert_eq!(newest_skip(skips).map(|skip| skip.id.as_str()), expected, "{case}");
    }
}
