// codechi:test zut
use super::read_observations;
use cjin_store::{DamagedRecord, Observation, RecordTime, Recorded};

#[test]
fn only_records_strictly_newer_than_the_keys_last_damage_may_answer() {
    let row = |time| Observation {
        time: RecordTime::At(time), id: time.to_string(), outcome: "fail".into(), cjin: None, reason: None, duration_ms: None,
    };
    let read = |time| Recorded::Read(row(time));
    let damage = |time| Recorded::Damaged(DamagedRecord { time: RecordTime::At(time), id: format!("d{time}"), reason: "bad".into() });
    for (name, observed, expected) in [
        ("no damage", Some(vec![read(1), read(2), read(3)]), vec![row(1), row(2), row(3)]),
        ("last damage", Some(vec![read(1), damage(1), read(2), damage(2), read(3)]), vec![row(3)]),
        ("none", None, vec![]),
    ] {
        assert_eq!(read_observations(observed.as_deref()), expected.iter().collect::<Vec<_>>(), "{name}");
        println!("{name}: passed");
    }
}
